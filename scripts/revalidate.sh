#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

fail() {
  echo "REVALIDATION_FAIL: $*" >&2
  exit 1
}

normal_dependencies() {
  local section="${2:-dependencies}"
  awk -v section="$section" '
    $0 == "[" section "]" { in_deps=1; next }
    /^\[/ { in_deps=0 }
    in_deps && /^[A-Za-z0-9_-]+[[:space:]]*=/ {
      key=$1; sub(/[[:space:]]*=.*$/, "", key); print key
    }
  ' "$1"
}

assert_dependencies() {
  local manifest="$1"
  local expected="$2"
  local actual
  actual="$(normal_dependencies "$manifest" "${3:-dependencies}")"
  [[ "$actual" == "$expected" ]] || fail "$manifest dependencies differ; expected [$expected], found [${actual:-none}]"
}

assert_no_dev_or_build_dependencies() {
  local manifest="$1"
  if grep -Eq '^\[(dev-dependencies|build-dependencies)\]$' "$manifest"; then
    fail "$manifest must not add dev/build dependencies at this layer"
  fi
}

assert_no_match() {
  local pattern="$1"
  local message="$2"
  shift 2
  if grep -R -n -E "$pattern" "$@"; then
    fail "$message"
  fi
}

for path in .gitignore LICENSE README.md AGENTS.md rust-toolchain.toml \
  docs/architecture/revalidation.md docs/architecture/layer-lock.md \
  docs/architecture/target-state.md docs/architecture/roadmap.md \
  docs/architecture/dependencies.md docs/architecture/stage9-application-assembly.md \
  docs/architecture/coding-standard.md \
  tests/smoke/Cargo.toml tests/smoke/tests/foundation.rs tests/smoke/tests/observability.rs \
  crates/audiacore-logging/Cargo.toml crates/audiacore-logging/src/lib.rs \
  .github/workflows/revalidation.yml; do
  [[ -f "$path" ]] || fail "missing required repository file: $path"
done

for path in CLAUDE.md COPILOT.md GEMINI.md QWEN.md pyproject.toml uv.lock \
  package.json package-lock.json Makefile .audiagentic .agents .qwen archive src \
  crates/audiacore-application scripts/revalidate-stage7.sh; do
  [[ ! -e "$path" ]] || fail "legacy/proof-only repository surface present: $path"
done

if find . -path './.git' -prune -o -path './target' -prune -o \
  \( -name '*.pyc' -o -name '*.rs.bk' -o -name '.DS_Store' \) -print -quit | grep -q .; then
  fail "generated/local artifact present in validation tree"
fi

assert_no_match 'audiacore-managed-config|ManagedConfig|managed_config|IO-MCONFIG|revalidate-stage7' \
  "retired terminology/proof scaffolding returned" \
  Cargo.toml README.md AGENTS.md crates tests .github \
  docs/architecture/layer-lock.md docs/architecture/target-state.md \
  docs/architecture/roadmap.md docs/architecture/dependencies.md

# Only the application-edge logging crate may directly use tracing.
for manifest in crates/*/Cargo.toml; do
  if [[ "$manifest" != "crates/audiacore-logging/Cargo.toml" ]] &&
     grep -Eq '^tracing(-subscriber)?[[:space:]]*=' "$manifest"; then
    fail "lower-level crate acquired direct tracing dependency: $manifest"
  fi
done

python scripts/check-rust-layout.py

rustc --version
cargo --version
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo clippy --workspace --lib --locked -- \
  -D warnings -D clippy::print_stdout -D clippy::print_stderr -D clippy::dbg_macro
cargo test --workspace --locked

echo "RUST_WORKSPACE_OK"

# Core: identity and opaque composition only.
core_manifest="crates/audiacore-core/Cargo.toml"
core_src="crates/audiacore-core/src"
if grep -Eq 'dependencies\]$' "$core_manifest"; then
  fail "core must have zero normal/dev/build dependencies"
fi
assert_no_match 'std::(fs|env|process|net)|tokio|tracing|serde|reqwest|FileHost|ProcessHost|Provider|Policy|Plugin|Registry' \
  "core contains later-layer/effect/runtime semantics" "$core_src"
for symbol in 'pub struct Application<C>' 'pub struct ExecutionContext' \
  'string_id!(ApplicationId' 'string_id!(ExecutionId' 'string_id!(CorrelationId'; do
  grep -RFq "$symbol" "$core_src" || fail "core missing $symbol"
done

# Stable errors: identity/category only.
errors_manifest="crates/audiacore-errors/Cargo.toml"
errors_src="crates/audiacore-errors/src"
if grep -Eq 'dependencies\]$' "$errors_manifest"; then
  fail "stable error identity must have zero normal/dev/build dependencies"
fi
assert_no_match 'std::(fs|env|process|net)|tokio|tracing|serde|reqwest|ErrorDefinition|canonical_message' \
  "stable errors contain presentation/effect semantics" "$errors_src"
for symbol in 'pub struct ErrorCode' 'pub enum ErrorCategory' 'pub trait CodedError'; do
  grep -RFq "$symbol" "$errors_src" || fail "stable errors missing $symbol"
done
[[ ! -e crates/audiacore-errors/errors.yaml ]] || fail "stable error identity must not own configured messages"

# Production coded errors and owner-local catalogues must match exactly.
python - <<'PY'
from pathlib import Path
import re
import sys

code_re = re.compile(r'const\s+[A-Z0-9_]+\s*:\s*ErrorCode\s*=\s*ErrorCode::new\("([A-Z][A-Z0-9-]*-\d{3})"\);')
yaml_code_re = re.compile(r'^([A-Z]{2,}(?:-[A-Z][A-Z0-9]*)+-\d{3}):\s*$', re.MULTILINE)
problems = []
all_yaml = {}
for crate in sorted(Path("crates").glob("audiacore-*")):
    rust_codes = set()
    src = crate / "src"
    if src.is_dir():
        for path in src.rglob("*.rs"):
            rust_codes.update(code_re.findall(path.read_text()))

    yaml_codes = set()
    catalogue = crate / "errors.yaml"
    if catalogue.is_file():
        text = catalogue.read_text()
        if re.search(r'^\s+kind:', text, re.MULTILINE):
            problems.append(f"{catalogue}: category must not be duplicated as kind")
        matches = yaml_code_re.findall(text)
        if len(matches) != len(set(matches)):
            problems.append(f"{catalogue}: duplicate top-level stable code")
        yaml_codes = set(matches)
        for code in yaml_codes:
            if code in all_yaml:
                problems.append(f"{code}: defined by both {all_yaml[code]} and {catalogue}")
            all_yaml[code] = catalogue

    if rust_codes != yaml_codes:
        missing = sorted(rust_codes - yaml_codes)
        extra = sorted(yaml_codes - rust_codes)
        if missing:
            problems.append(f"{crate}: production codes missing from errors.yaml: {missing}")
        if extra:
            problems.append(f"{crate}: errors.yaml codes without production identity: {extra}")

if problems:
    print("REVALIDATION_FAIL: error catalogue ownership/schema mismatch", file=sys.stderr)
    for problem in problems:
        print(f"  - {problem}", file=sys.stderr)
    raise SystemExit(1)
PY

echo "ERROR_CONTRACT_OK"

# Pure foundation primitives.
sensitive_dir="crates/audiacore-sensitive"
assert_dependencies "$sensitive_dir/Cargo.toml" "audiacore-errors"
assert_no_dev_or_build_dependencies "$sensitive_dir/Cargo.toml"
assert_no_match 'std::(fs|env|process|net)|tokio|tracing|serde|reqwest|audiacore-(core|host|config)' \
  "sensitive values contain upward/effect/runtime semantics" "$sensitive_dir/src"
for symbol in 'pub struct Sensitive<T>' 'pub struct SensitiveKey' 'pub fn redact_text'; do
  grep -RFq "$symbol" "$sensitive_dir/src" || fail "sensitive values missing $symbol"
done

reconcile_manifest="crates/audiacore-reconcile/Cargo.toml"
reconcile_src="crates/audiacore-reconcile/src"
assert_no_dev_or_build_dependencies "$reconcile_manifest"
assert_no_match 'std::(fs|env|process|net)|tokio|tracing|serde|reqwest|audiacore-|ErrorCode|CodedError|ResourceId|OwnerId|Ownership|Authority|Policy' \
  "reconcile acquired resource/ownership/effect/policy semantics" "$reconcile_src"
grep -RFq 'pub enum ReconcileAction<T>' "$reconcile_src" || fail "reconciliation action missing"
grep -RFq 'pub fn plan<T>' "$reconcile_src" || fail "reconciliation planner missing"

template_manifest="crates/audiacore-template/Cargo.toml"
template_src="crates/audiacore-template/src"
assert_dependencies "$template_manifest" "$(printf '%s\n' audiacore-errors serde_json)"
assert_no_dev_or_build_dependencies "$template_manifest"
assert_no_match 'std::(fs|env|process|net)|tokio|tracing|reqwest|audiacore-(core|host|config)' \
  "template contains effects/upward semantics" crates/audiacore-template/src
for symbol in 'pub struct Template' 'TemplateContext' 'pub fn render'; do
  grep -RFq "$symbol" "$template_src" || fail "template missing $symbol"
done

catalog_manifest="crates/audiacore-error-catalog/Cargo.toml"
catalog_src="crates/audiacore-error-catalog/src"
assert_dependencies "$catalog_manifest" "$(printf '%s\n' audiacore-errors audiacore-template serde yaml_serde)"
assert_no_dev_or_build_dependencies "$catalog_manifest"
assert_no_match 'std::(fs|env|process|net)|tokio|tracing|reqwest|audiacore-(core|config|host|host-native|events|workflow|time|managed-content)' \
  "error catalogue contains discovery/effects/upward semantics" "$catalog_src"
for symbol in ErrorDefinition ErrorCatalogue RenderedError ErrorCatalogueError; do
  grep -RFq "$symbol" "$catalog_src" || fail "error catalogue missing $symbol"
done
for op in register_yaml overlay_yaml render; do
  grep -RFq "pub fn $op" "$catalog_src" || fail "error catalogue missing $op"
done
assert_no_match 'kind:[[:space:]]*String|raw.kind|InvalidKind|OnceLock|OnceCell|lazy_static|ErrorRegistry' \
  "error catalogue regained duplicate category/global registry semantics" "$catalog_src"

echo "FOUNDATION_PRIMITIVES_OK"

# Maintained application-edge observability, restored from Stage 7 proof.
logging_manifest="crates/audiacore-logging/Cargo.toml"
logging_src="crates/audiacore-logging/src"
assert_dependencies "$logging_manifest" "$(printf '%s\n' audiacore-core audiacore-errors tracing tracing-subscriber)"
for symbol in 'pub fn execution_span' 'pub fn log_coded_failure' 'pub fn stderr_subscriber' 'pub fn subscriber_with_writer'; do
  grep -RFq "$symbol" "$logging_src" || fail "standard logging API missing $symbol"
done
assert_no_match 'set_global_default|\.try_init\(|\.init\(' \
  "logging library must not initialize global subscriber" "$logging_src"


# Configuration resolves content already acquired by the caller.
config_manifest="crates/audiacore-config/Cargo.toml"
config_src="crates/audiacore-config/src"
assert_dependencies "$config_manifest" "$(printf '%s\n' audiacore-errors serde toml)"
assert_no_match 'std::(fs|env|process|net)|tokio|tracing|reqwest|audiacore-(core|host)|Policy|from_env|from_file|read_to_string' \
  "config acquired source effects/policy/upward semantics" crates/audiacore-config/src
for symbol in ConfigLayerId ConfigRevision 'ResolvedConfig<T>' ConfigLayers; do
  grep -RFq "$symbol" "$config_src" || fail "config missing $symbol"
done
grep -RFq 'pub fn merge_toml' "$config_src" || fail "in-memory TOML merge missing"

# Host contracts and native adapters.
host_manifest="crates/audiacore-host/Cargo.toml"
host_src="crates/audiacore-host/src"
assert_dependencies "$host_manifest" "$(printf '%s\n' audiacore-errors audiacore-sensitive)"
assert_no_dev_or_build_dependencies "$host_manifest"
assert_no_match 'std::(fs|env|process|net)|tokio|tracing|serde|reqwest|audiacore-(config|core)|ManagedContent|Recipe|Provider|PackageManager' \
  "host contract contains native/application/content semantics" crates/audiacore-host/src
for symbol in FileReadAuthority FileWriteAuthority FileHost ProcessAuthority ProcessRequest ProcessStdio ProcessExit ProcessChild ProcessHost; do
  grep -RFq "$symbol" "$host_src" || fail "host contract missing $symbol"
done
grep -RFq 'Sensitive<OsString>' "$host_src" || fail "process environment values must be sensitive"
grep -RFq 'inherit_environment: false' "$host_src" || fail "ambient process environment must default off"

native_manifest="crates/audiacore-host-native/Cargo.toml"
native_src="crates/audiacore-host-native/src"
assert_dependencies "$native_manifest" "$(printf '%s\n' audiacore-host cap-std)"
assert_no_match 'tokio|tracing|serde|reqwest|audiacore-(config|core|errors)|ManagedContent|Recipe|Policy|Provider' \
  "native host contains upward/application/content semantics" "$native_src"
grep -RFq 'impl FileHost for NativeFileHost' "$native_src/file.rs" || fail "NativeFileHost missing"
grep -RFq 'Dir::open_ambient_dir' "$native_src/file.rs" || fail "native file authority must acquire Dir capability"
grep -RFq 'dir.read' "$native_src/file.rs" || fail "native file reads must be capability-relative"
grep -RFq 'dir.remove_file' "$native_src/file.rs" || fail "native file removals must be capability-relative"
grep -RFq 'dir.open_with' "$native_src/file_store.rs" || fail "temporary creation must be capability-relative"
grep -RFq 'dir.rename' "$native_src/file_store.rs" || fail "atomic rename must be capability-relative"
for file in "$native_src/file.rs" "$native_src/file_store.rs"; do
  if sed '/^#\[cfg(test)\]/,$d' "$file" | grep -Eq 'fs::(canonicalize|read|write|remove_file|symlink_metadata|rename)'; then
    fail "$file reintroduced ambient std::fs target operations"
  fi
done
grep -RFq 'impl ProcessHost for NativeProcessHost' "$native_src/process.rs" || fail "NativeProcessHost missing"
grep -RFq 'command.env_clear()' "$native_src/process.rs" || fail "native process must clear ambient environment by default"
grep -RFq 'impl Drop for NativeProcess' "$native_src/process.rs" || fail "owned child cleanup missing"

echo "HOST_BOUNDARIES_OK"

# Reusable capabilities.
events_manifest="crates/audiacore-events/Cargo.toml"
events_src="crates/audiacore-events/src"
assert_dependencies "$events_manifest" "$(printf '%s\n' audiacore-core audiacore-errors)"
assert_no_match 'std::(fs|env|process|net)|tokio|tracing|serde|reqwest|audiacore-(host|config|host-native)' \
  "events contains effects/runtime/config coupling" crates/audiacore-events/src
for symbol in EventId EventStreamId CausationId EventSequence EventCursor EventPolicy EventEnvelope EventPage EventStream; do
  grep -RFq "$symbol" "$events_src" || fail "events missing $symbol"
done
assert_no_match 'EventBus|EventBroker|Publisher|Subscriber|Subscription|Retry|Scheduler|Transport' \
  "events regained broker/runtime semantics" "$events_src"

workflow_manifest="crates/audiacore-workflow/Cargo.toml"
workflow_src="crates/audiacore-workflow/src"
assert_dependencies "$workflow_manifest" "audiacore-errors"
assert_no_match 'std::(fs|env|process|net|time)|SystemTime|Instant|tokio|tracing|serde|reqwest|audiacore-(core|events|config|host|host-native)' \
  "workflow contains effects/clock/runtime/upward coupling" crates/audiacore-workflow/src
for symbol in WorkflowInstanceId WorkflowStatus WorkflowDefinition WorkflowTransition WorkflowInstance WorkflowReceipt WorkflowSnapshot WorkflowError; do
  grep -RFq "$symbol" "$workflow_src" || fail "workflow missing $symbol"
done
assert_no_match 'Workflow(Store|Repository|Persistence|Scheduler|Manager|Registry)|Retry|Backoff|Compensation|TaskExecutor' \
  "workflow regained persistence/runtime/manager semantics" "$workflow_src"

time_manifest="crates/audiacore-time/Cargo.toml"
time_src="crates/audiacore-time/src/lib.rs"
assert_dependencies "$time_manifest" "audiacore-errors"
assert_no_match 'std::(fs|env|process|net|time)|SystemTime|Instant|tokio|tracing|serde|reqwest|audiacore-(core|events|workflow|config|host|host-native)' \
  "time contains effects/clock/runtime/upward coupling" crates/audiacore-time/src
for symbol in Timestamp Deadline TimerId TimerSet; do
  grep -RFq "$symbol" "$time_src" || fail "time missing $symbol"
done
assert_no_match 'Clock|TimeProvider|TimerManager|TimerRegistry|Scheduler|Task|Sleep|Retry|Backoff' \
  "time regained clock/scheduler/runtime semantics" "$time_src"

managed_manifest="crates/audiacore-managed-content/Cargo.toml"
managed_src="crates/audiacore-managed-content/src"
assert_dependencies "$managed_manifest" "$(printf '%s\n' audiacore-errors audiacore-host audiacore-reconcile)"
assert_no_dev_or_build_dependencies "$managed_manifest"
assert_no_match 'std::(fs|env|process|net)|tokio|tracing|serde|reqwest|audiacore-(core|events|workflow|time|config|host-native)|OwnerId|OwnershipMismatch|ContributionId|Policy' \
  "Managed Content whole-file slice contains source/native/ownership/upward semantics" crates/audiacore-managed-content/src
for symbol in ManagedContentTarget ManagedContentPlan ManagedContentApplyResult ManagedContentError; do
  grep -RFq "$symbol" "$managed_src" || fail "Managed Content slice missing $symbol"
done
grep -RFq 'reconcile_presence' "$managed_src" || fail "Managed Content planning must delegate to reconcile"
grep -RFq 'host.write(authority, plan.target().path()' "$managed_src" || fail "Managed Content apply must use plan-bound target"
grep -RFq 'host.remove(authority, plan.target().path()' "$managed_src" || fail "Managed Content delete must use plan-bound target"
assert_no_match 'Parser|Watcher|Scheduler|Retry|Backoff|Cas|CAS|Manager|Registry|Receipt' \
  "Managed Content whole-file slice regained unearned semantics" "$managed_src"

echo "CAPABILITY_LAYERS_OK"

# Repository-level black-box smoke composition.
smoke_manifest="tests/smoke/Cargo.toml"
assert_dependencies "$smoke_manifest" "$(printf '%s\n' \
  audiacore-core audiacore-errors audiacore-events audiacore-host \
  audiacore-host-native audiacore-logging audiacore-managed-content tracing)" dev-dependencies
assert_dependencies "$smoke_manifest" ""
[[ -z "$(normal_dependencies "$smoke_manifest" build-dependencies)" ]] || fail "smoke tests must not declare build dependencies"
assert_no_match 'git[[:space:]]*=|registry[[:space:]]*=|version[[:space:]]*=' \
  "smoke tests must consume only workspace path crates" "$smoke_manifest"
grep -RFq 'Application::new' tests/smoke/tests/foundation.rs || fail "smoke test must exercise Application<C>"
grep -RFq 'ManagedContentApplyResult::Created' tests/smoke/tests/foundation.rs || fail "smoke test must prove a create effect"
grep -RFq 'ManagedContentApplyResult::Noop' tests/smoke/tests/foundation.rs || fail "smoke test must prove idempotent noop"
grep -RFq 'EventStream::new' tests/smoke/tests/foundation.rs || fail "smoke test must exercise the event stream"
grep -RFq 'execution_span' tests/smoke/tests/observability.rs || fail "smoke test must prove structured tracing"
grep -RFq 'log_coded_failure' tests/smoke/tests/observability.rs || fail "smoke test must prove coded failure logging"

echo "SMOKE_COMPOSITION_OK"

# Global locks.
assert_no_match 'set_global_default|tracing_subscriber::.*\.init\(|tracing_subscriber::.*try_init\(' \
  "library code owns a global tracing subscriber" crates/*/src
assert_no_match 'ServiceRegistry|ProviderRegistry|PolicyRegistry|ServiceLocator|DependencyContainer|GlobalRuntime|GlobalContext' \
  "registry/container semantics returned" crates/*/src

grep -RFq 'Sources provide data' docs/architecture/layer-lock.md || fail "governing layer rule missing"
grep -RFq 'no current application-assembly crate' docs/architecture/layer-lock.md || fail "application assembly boundary missing"
grep -RFq 'Application assembly' docs/architecture/target-state.md || fail "target application assembly missing"
grep -RFq 'External component sourcing' docs/architecture/target-state.md || fail "target external sourcing missing"
grep -RFq 'Managed package lifecycle' docs/architecture/target-state.md || fail "target package lifecycle missing"
grep -RFq 'Managed Content partial/structured ownership' docs/architecture/target-state.md || fail "target Managed Content expansion missing"

echo "AUDIACORE_REVALIDATION_OK"
