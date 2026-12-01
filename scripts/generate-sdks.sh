#!/usr/bin/env bash
set -Eeuo pipefail

usage() {
  cat <<'EOF'
Usage: scripts/generate-sdks.sh [python|typescript|go|all]

Generates SDK protocol bindings from crates/proto/proto.

Required tools by target:
  python      python3 or PYTHON_BIN, grpcio-tools, betterproto[compiler]
  typescript  protoc, protoc-gen-es, protoc-gen-connect-es
  go          protoc, protoc-gen-go, protoc-gen-connect-go

Run scripts/setup-python-sdk.sh to create sdks/python/.venv with the Python
generation and test dependencies.
EOF
}

die() {
  printf 'error: %s\n' "$*" >&2
  exit 1
}

info() {
  printf '==> %s\n' "$*"
}

require_command() {
  command -v "$1" >/dev/null 2>&1 || die "missing required command: $1"
}

require_python_module() {
  local python_bin="$1"
  local module="$2"

  "$python_bin" -c "import ${module}" >/dev/null 2>&1 ||
    die "missing required Python module: ${module}; run scripts/setup-python-sdk.sh or set PYTHON_BIN"
}

script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)"
repo_root="$(cd -- "$script_dir/.." && pwd -P)"
proto_root="$repo_root/crates/proto/proto"
default_python="$repo_root/sdks/python/.venv/bin/python"
python_bin="${PYTHON_BIN:-python3}"

if [[ -z "${PYTHON_BIN:-}" && -x "$default_python" ]]; then
  python_bin="$default_python"
fi

target="${1:-all}"

case "$target" in
  python|typescript|go|all|-h|--help) ;;
  *) die "unknown target '$target'";;
esac

if [[ "$target" == "-h" || "$target" == "--help" ]]; then
  usage
  exit 0
fi

[[ -d "$proto_root" ]] || die "proto root not found: $proto_root"

proto_files=(
  "$proto_root/nightbridge/common/v1/common.proto"
  "$proto_root/nightbridge/daemon/v1/daemon.proto"
  "$proto_root/nightbridge/peers/v1/peers.proto"
  "$proto_root/nightbridge/transfers/v1/transfers.proto"
  "$proto_root/nightbridge/inbox/v1/inbox.proto"
  "$proto_root/nightbridge/events/v1/events.proto"
)

for proto_file in "${proto_files[@]}"; do
  [[ -f "$proto_file" ]] || die "proto file not found: $proto_file"
done

generate_python() {
  local out_dir="$repo_root/sdks/python/src/nightbridge/gen"

  require_command "$python_bin"
  require_python_module "$python_bin" grpc_tools.protoc
  require_python_module "$python_bin" betterproto
  mkdir -p "$out_dir"

  info "generating Python betterproto bindings"
  PATH="$(dirname "$python_bin"):$PATH" "$python_bin" -m grpc_tools.protoc \
    -I "$proto_root" \
    --python_betterproto_out="$out_dir" \
    "${proto_files[@]}"
}

generate_typescript() {
  local out_dir="$repo_root/sdks/typescript/gen"

  require_command protoc
  require_command protoc-gen-es
  require_command protoc-gen-connect-es
  mkdir -p "$out_dir"

  info "generating TypeScript protobuf/connect bindings"
  protoc \
    -I "$proto_root" \
    --es_out="$out_dir" \
    --es_opt=target=ts \
    --connect-es_out="$out_dir" \
    --connect-es_opt=target=ts \
    "${proto_files[@]}"
}

generate_go() {
  local out_dir="$repo_root/sdks/go/gen"
  local module="github.com/chrnx/night-bridge/sdks/go/gen"

  require_command protoc
  require_command protoc-gen-go
  require_command protoc-gen-connect-go
  mkdir -p "$out_dir"

  info "generating Go protobuf/connect bindings"
  protoc \
    -I "$proto_root" \
    --go_out="$out_dir" \
    --go_opt=paths=source_relative \
    --go_opt=Mnightbridge/common/v1/common.proto="$module/nightbridge/common/v1" \
    --go_opt=Mnightbridge/daemon/v1/daemon.proto="$module/nightbridge/daemon/v1" \
    --go_opt=Mnightbridge/peers/v1/peers.proto="$module/nightbridge/peers/v1" \
    --go_opt=Mnightbridge/transfers/v1/transfers.proto="$module/nightbridge/transfers/v1" \
    --go_opt=Mnightbridge/inbox/v1/inbox.proto="$module/nightbridge/inbox/v1" \
    --go_opt=Mnightbridge/events/v1/events.proto="$module/nightbridge/events/v1" \
    --connect-go_out="$out_dir" \
    --connect-go_opt=paths=source_relative \
    --connect-go_opt=Mnightbridge/common/v1/common.proto="$module/nightbridge/common/v1" \
    --connect-go_opt=Mnightbridge/daemon/v1/daemon.proto="$module/nightbridge/daemon/v1" \
    --connect-go_opt=Mnightbridge/peers/v1/peers.proto="$module/nightbridge/peers/v1" \
    --connect-go_opt=Mnightbridge/transfers/v1/transfers.proto="$module/nightbridge/transfers/v1" \
    --connect-go_opt=Mnightbridge/inbox/v1/inbox.proto="$module/nightbridge/inbox/v1" \
    --connect-go_opt=Mnightbridge/events/v1/events.proto="$module/nightbridge/events/v1" \
    "${proto_files[@]}"
}

case "$target" in
  python)
    generate_python
    ;;
  typescript)
    generate_typescript
    ;;
  go)
    generate_go
    ;;
  all)
    generate_python
    generate_typescript
    generate_go
    ;;
esac
