#!/bin/sh
# Prints the licences of all Rust libraries inside the programs.
set -eu
title() { printf '%078d\n%s\n\n' 0 "$1" | sed '1s/0/=/g'; }
mit() {
    cat <<'EOF'

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
EOF
}

list=$(cargo tree --locked -p unglorious-cli -p unglorious-gui -e normal,no-proc-macro \
    --prefix none --format '{p}|{l}')
# Without our own crates, which come from a folder.
list=$(echo "$list" | grep ' v' | grep -v '(/' | sed 's/ (\*)$//' | sort -u)
[ -n "$list" ]
echo "$list" | while IFS='|' read -r library licence; do
    name=${library% v*}
    version=${library##* v}
    title "$name $version, $licence"
    cd "$CARGO_HOME"/registry/src/*/"$name-$version"
    # One is enough where there is a choice.
    if [ -f LICENSE-MIT ]; then
        cat LICENSE-MIT
    elif ls LICENSE* >/dev/null 2>&1; then
        cat LICENSE*
    else
        # CXX-Qt comes without the text and names its authors in the files.
        case $licence in *MIT*) ;; *) echo "No licence: $name" >&2; exit 1 ;; esac
        grep -rhoE 'SPDX-FileCopyrightText: .*' src include | sed 's/^[^:]*: /Copyright /' | sort -u
        mit
    fi
    echo
done

title "Rust standard library, MIT OR Apache-2.0"
echo "Copyright (c) The Rust Project Developers"
mit
echo
title "Unicode data in the Rust standard library, Unicode-3.0"
cat "$CARGO_HOME"/registry/src/*/unicode-ident-*/LICENSE-UNICODE
