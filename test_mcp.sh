#!/bin/bash

# MCP Server Test Script
# Tests the basic MCP protocol flow

echo "=== MCP Server Behavior Test ==="
echo ""

# Build the project first
echo "Building the project..."
cargo build --quiet
echo ""

# Create test input file
cat > /tmp/mcp_test_input.json << 'EOF'
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{"roots":{"listChanged":true},"sampling":{}},"clientInfo":{"name":"test-client","version":"1.0.0"}}}
{"jsonrpc":"2.0","method":"initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/list"}
{"jsonrpc":"2.0","id":3,"method":"ping"}
EOF

echo "Sending test requests to MCP server:"
echo ""
echo "1. initialize request"
echo "2. initialized notification"
echo "3. tools/list request"
echo "4. ping request"
echo ""
echo "=== Server Responses ==="
echo ""

# Run the server with test input
cat /tmp/mcp_test_input.json | cargo run --quiet 2>&1

# Cleanup
rm /tmp/mcp_test_input.json

echo ""
echo "=== Test Complete ==="
