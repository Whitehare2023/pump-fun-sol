#!/bin/bash

solana-keygen new --no-bip39-passphrase -o ./keys/admin.json

solana-keygen new --no-bip39-passphrase -o ./keys/platform.json

solana-keygen new --no-bip39-passphrase -o ./keys/user.json

solana-keygen new --no-bip39-passphrase -o ./keys/acceptor.json