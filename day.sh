#!/usr/bin/env bash

DAY=$(printf %02d "$((10#$1))")

echo "$DAY"

if [[ -e "./src/bin/$DAY.rs" ]]; then
    echo "./src/bin/$DAY.rs already exists" >&2
    exit 1
fi

cp ./src/template/xx.rs "./src/bin/$DAY.rs"

touch "./data/examples/$DAY.txt"
touch "./data/inputs/$DAY.txt"
