.PHONY: build test run clean check cli

BUILD_DIR := build
CORE_MANIFEST := core/Cargo.toml

build:
	cargo build --manifest-path $(CORE_MANIFEST) --release
	cmake -S ui -B $(BUILD_DIR) -G Ninja -DCMAKE_BUILD_TYPE=Release
	cmake --build $(BUILD_DIR)

test:
	cargo test --manifest-path $(CORE_MANIFEST)
	@if [ -f $(BUILD_DIR)/CTestTestfile.cmake ]; then ctest --test-dir $(BUILD_DIR) --output-on-failure; fi

run: build
	./$(BUILD_DIR)/max-monitor

cli:
	cargo run --manifest-path $(CORE_MANIFEST) --bin max-monitor-cli -- snapshot

check:
	bash /data/Codes/AGENTS/tools/check-agents.sh .

clean:
	rm -rf $(BUILD_DIR) core/target
