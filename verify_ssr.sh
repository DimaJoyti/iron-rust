#!/bin/bash

echo "🔍 Verifying Iron SSR Implementation"
echo "===================================="
echo ""

echo "📁 File Structure:"
tree iron-core/src/ssr -I target 2>/dev/null || ls -R iron-core/src/ssr/
echo ""

echo "📊 File Sizes:"
du -sh iron-core/src/ssr/*.rs
echo ""

echo "✅ Created Files:"
for file in mod.rs config.rs render.rs handler.rs state.rs; do
    if [ -f "iron-core/src/ssr/$file" ]; then
        echo "  ✓ iron-core/src/ssr/$file"
    else
        echo "  ✗ iron-core/src/ssr/$file (missing)"
    fi
done
echo ""

echo "📝 Example File:"
if [ -f "iron-core/examples/leptos_ssr.rs" ]; then
    echo "  ✓ iron-core/examples/leptos_ssr.rs"
    wc -l iron-core/examples/leptos_ssr.rs
else
    echo "  ✗ iron-core/examples/leptos_ssr.rs (missing)"
fi
echo ""

echo "📚 Documentation:"
if [ -f "iron-core/src/ssr/README.md" ]; then
    echo "  ✓ iron-core/src/ssr/README.md"
fi
if [ -f "SSR_IMPLEMENTATION.md" ]; then
    echo "  ✓ SSR_IMPLEMENTATION.md"
fi
echo ""

echo "🔧 Integration:"
grep -q "pub mod ssr" iron-core/src/lib.rs && echo "  ✓ SSR module exported in lib.rs" || echo "  ✗ SSR module not exported"
grep -q "leptos_ssr" iron-core/Cargo.toml && echo "  ✓ Example added to Cargo.toml" || echo "  ✗ Example not added"
echo ""

echo "✨ Summary:"
echo "  Total SSR files: $(ls -1 iron-core/src/ssr/*.rs 2>/dev/null | wc -l)"
echo "  Total lines of code: $(cat iron-core/src/ssr/*.rs 2>/dev/null | wc -l)"
echo "  Example lines: $(cat iron-core/examples/leptos_ssr.rs 2>/dev/null | wc -l)"
