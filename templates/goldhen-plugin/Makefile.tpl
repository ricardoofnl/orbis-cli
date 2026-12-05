PROJECT := {{project_name}}
SDK     := vendor/goldhen-sdk
BUILD   := build
SRC     := source

UNAME_S := $(shell uname -s)
ifeq ($(UNAME_S),Darwin)
BIN := bin/macos
else
BIN := bin/linux
endif

CC           := clang
LD           := ld.lld
AR           := llvm-ar
CREATE_FSELF := $(BIN)/create-fself

PS4_CFLAGS := --target=x86_64-pc-freebsd12-elf -fPIC -funwind-tables -c \
	-isysroot $(OO_PS4_TOOLCHAIN) -isystem $(OO_PS4_TOOLCHAIN)/include \
	-I$(SDK)/include -Iinclude

CRT_CFLAGS := -target x86_64-pc-linux-gnu -ffreestanding -nostdlib -fno-builtin -fPIC \
	-isysroot $(OO_PS4_TOOLCHAIN) -isystem $(OO_PS4_TOOLCHAIN)/include -c

SOURCES := $(wildcard $(SRC)/*.c)
OBJECTS := $(patsubst $(SRC)/%.c,$(BUILD)/%.o,$(SOURCES))

.PHONY: sdk all prx clean

all: prx

prx: $(BUILD)/plugin.prx

# the plugin links against the vendored sdk, so it is always built first
sdk:
	@mkdir -p $(SDK)/build
	$(CC) $(CRT_CFLAGS) $(SDK)/crt/crtprx.c -o $(SDK)/build/crtprx.o
	@set -e; for f in $(SDK)/source/*.c; do \
		$(CC) $(PS4_CFLAGS) $$f -o $(SDK)/build/`basename $$f .c`.o; \
	done
	$(AR) --format=bsd rcs $(SDK)/libGoldHEN_Hook.a $(SDK)/build/*.o

$(BUILD)/plugin.prx: $(BUILD)/plugin.oelf
	@echo "built $(BUILD)/plugin.prx"

$(BUILD)/plugin.oelf: $(BUILD)/plugin.elf
	$(CREATE_FSELF) -in=$(BUILD)/plugin.elf -out=$(BUILD)/plugin.oelf --lib=$(BUILD)/plugin.prx --paid 0x3800000000000011

$(BUILD)/plugin.elf: $(OBJECTS) | sdk
	$(LD) $(SDK)/build/crtprx.o $(OBJECTS) -o $@ -m elf_x86_64 -pie \
		--script $(OO_PS4_TOOLCHAIN)/link.x -e _init --eh-frame-hdr \
		-L$(OO_PS4_TOOLCHAIN)/lib -L$(SDK) -lSceLibcInternal -lGoldHEN_Hook -lkernel -lSceSysmodule

$(BUILD)/%.o: $(SRC)/%.c
	@mkdir -p $(BUILD)
	$(CC) $(PS4_CFLAGS) $< -o $@

clean:
	rm -rf $(BUILD)
	rm -rf $(SDK)/build $(SDK)/libGoldHEN_Hook.a
