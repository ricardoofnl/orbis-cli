# {{title}} - PS5 payload build
# Requires PS5_PAYLOAD_SDK to point at the payload SDK root.

TARGET := {{project_name}}
BUILD  := build

ifeq ($(strip $(PS5_PAYLOAD_SDK)),)
  $(error PS5_PAYLOAD_SDK is not set; export it to the PS5 payload SDK root)
endif

include $(PS5_PAYLOAD_SDK)/toolchain/prospero.mk

.PHONY: all elf clean

all: elf

elf: $(BUILD)/hello.elf

$(BUILD)/hello.elf: source/main.c
	mkdir -p $(BUILD)
	$(PS5_PAYLOAD_SDK)/bin/prospero-clang -Wall -Werror -g -o $@ $<

clean:
	rm -rf $(BUILD)
