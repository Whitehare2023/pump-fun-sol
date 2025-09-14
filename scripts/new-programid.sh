#!/bin/bash

solana-keygen new --force --no-bip39-passphrase -o ./target/deploy/new_pump_2-keypair.json
anchor keys sync
anchor keys list