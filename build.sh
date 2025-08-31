#!/bin/bash

cargo build-sbf --release
echo "Build complete. Program at: target/deploy/solana_borg.so"