#!/bin/bash

set -x

SERVICE_NAME=$1
SERVICE_DIR=$2

BUILD_DIR=$(pwd)

cd "$SERVICE_DIR" || exit

echo "Check .lock file $SERVICE_NAME/Cargo.lock"
md5sum Cargo.lock

echo "Building release version of $SERVICE_NAME..."
cargo build --target=x86_64-unknown-linux-musl --release --target-dir .

echo "Creating lambda bootstrap of $SERVICE_NAME..."
cp "./x86_64-unknown-linux-musl/release/$SERVICE_NAME" ./bootstrap && zip "/home/rust/$SERVICE_NAME.zip" bootstrap && rm ./bootstrap

cd "$BUILD_DIR" || exit

echo "Copying bootstrap zip to target..."
sudo cp "./$SERVICE_NAME.zip" "$SERVICE_DIR/"

echo "Done"
