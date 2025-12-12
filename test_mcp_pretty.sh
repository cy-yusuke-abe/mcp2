#!/bin/bash

# MCP Server Pretty Test Script
# Tests the MCP protocol flow with formatted output

set -e

echo "=== MCP Server Behavior Test (Pretty) ==="
echo ""

# Check if jq is installed
if ! command -v jq &> /dev/null; then
    echo "Error: jq is not installed. Please install it with: brew install jq"
    exit 1
fi

# Build the project first
echo "Building the project..."
cargo build --quiet 2>&1
echo "✓ Build complete"
echo ""

# Create input file with all test requests
cat > /tmp/mcp_test_input.jsonl << 'EOF'
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{"roots":{"listChanged":true},"sampling":{}},"clientInfo":{"name":"test-client","version":"1.0.0"}}}
{"jsonrpc":"2.0","method":"initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/list"}
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"echo_like_dora","arguments":{"words":"こんにちは"}}}
{"jsonrpc":"2.0","id":4,"method":"ping"}
{"jsonrpc":"2.0","id":5,"method":"unknown/method"}
EOF

# Store test descriptions
declare -a descriptions=(
    "Initialize connection"
    "Initialization complete notification"
    "List available tools"
    "Call echo_like_dora tool"
    "Ping server"
    "Unknown method (should return error)"
)

# Run server and capture output
echo "Running MCP server with test requests..."
echo ""

responses=$(cat /tmp/mcp_test_input.jsonl | cargo run --quiet 2>&1)

# Parse and display each request/response pair
i=0
while IFS= read -r request; do
    method=$(echo "$request" | jq -r '.method')
    id=$(echo "$request" | jq -r '.id // "N/A"')
    description="${descriptions[$i]}"

    echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
    echo "📤 Request #$((i+1)): $description"
    echo "   Method: $method"
    echo "   ID: $id"
    echo ""
    echo "$request" | jq '.'
    echo ""

    i=$((i+1))
done < /tmp/mcp_test_input.jsonl

# Display all responses
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "📥 Server Responses:"
echo ""

if [ -n "$responses" ]; then
    # Split responses by line and format each
    response_num=1
    while IFS= read -r line; do
        if [ -n "$line" ]; then
            echo "Response #$response_num:"
            echo "$line" | jq '.'
            echo ""
            response_num=$((response_num+1))
        fi
    done <<< "$responses"
else
    echo "(No responses received)"
fi

# Cleanup
rm /tmp/mcp_test_input.jsonl

echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""
echo "✓ All tests complete!"
echo ""
