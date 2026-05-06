#!/bin/sh
if [ $# -eq 0 ]; then
  set -- google.com
fi

build_messages() {
  printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"test","version":"0.1.0"}}}'
  printf '%s\n' '{"jsonrpc":"2.0","method":"notifications/initialized"}'
  id=2
  for domain in "$@"; do
    printf '%s\n' "{\"jsonrpc\":\"2.0\",\"id\":$id,\"method\":\"tools/call\",\"params\":{\"name\":\"dns_lookup\",\"arguments\":{\"domain\":\"$domain\"}}}"
    id=$((id + 1))
  done
}

RESULTS=$(build_messages "$@" | cargo run 2>/dev/null | tail -n +2)

python3 - "$RESULTS" "$@" <<'EOF'
import sys, json

lines = sys.argv[1].strip().splitlines()
domains = sys.argv[2:]

for i, domain in enumerate(domains):
    data = json.loads(lines[i])
    text = data["result"]["content"][0]["text"]

    print(f"## DNS Lookup: {domain}")
    print()
    print("| Type | Value |")
    print("|------|-------|")
    for line in text.strip().splitlines():
        if " : " in line:
            record_type, value = line.split(" : ", 1)
            print(f"| {record_type.strip()} | {value.strip()} |")
    print()
EOF
