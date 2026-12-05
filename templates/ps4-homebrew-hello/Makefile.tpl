# {{title}} ({{title_id}}) - OpenOrbis PS4 build
# Requires OO_PS4_TOOLCHAIN to point at the toolchain root.

TARGET     := {{project_name}}
TITLE      := {{title}}
TITLE_ID   := {{title_id}}
CONTENT_ID := {{content_id}}
APP_VER    := {{app_ver}}
AUTHOR     := {{author}}

TOOLCHAIN  := $(OO_PS4_TOOLCHAIN)
BUILD      := build

UNAME_S := $(shell uname -s)
ifeq ($(UNAME_S),Darwin)
  CDIR := macos
else ifeq ($(UNAME_S),Linux)
  CDIR := linux
else
  CDIR := windows
endif

ifeq ($(strip $(TOOLCHAIN)),)
  $(error OO_PS4_TOOLCHAIN is not set; export it to the OpenOrbis toolchain root)
endif

CC      := clang
LD      := ld.lld
CREATE_FSELF := $(TOOLCHAIN)/bin/$(CDIR)/create-fself
CREATE_GP4   := $(TOOLCHAIN)/bin/$(CDIR)/create-gp4
PKGTOOL      := $(TOOLCHAIN)/bin/$(CDIR)/PkgTool.Core

CFLAGS  := --target=x86_64-pc-freebsd12-elf -fPIC -funwind-tables -isysroot $(TOOLCHAIN) -isystem $(TOOLCHAIN)/include
LDFLAGS := -m elf_x86_64 -pie --script $(TOOLCHAIN)/link.x --eh-frame-hdr -L$(TOOLCHAIN)/lib -lc -lkernel $(TOOLCHAIN)/lib/crt1.o

SOURCES := source/main.c
OBJS    := $(patsubst source/%.c,$(BUILD)/%.o,$(SOURCES))

SFO       := sce_sys/param.sfo
PKG_FILES := $(BUILD)/eboot.bin $(SFO) sce_sys/icon0.png sce_sys/about/right.sprx

# PkgTool.Core is a .NET tool and needs invariant globalization
export DOTNET_SYSTEM_GLOBALIZATION_INVARIANT := 1

.PHONY: all elf eboot pkg clean

all: pkg

elf: $(BUILD)/app.elf

eboot: $(BUILD)/eboot.bin

pkg: $(BUILD)/pkg.gp4
	$(PKGTOOL) pkg_build $< $(BUILD)

$(BUILD)/%.o: source/%.c
	mkdir -p $(BUILD)
	$(CC) $(CFLAGS) -c -o $@ $<

$(BUILD)/app.elf: $(OBJS)
	$(LD) $(OBJS) -o $@ $(LDFLAGS)

$(BUILD)/eboot.bin: $(BUILD)/app.elf
	$(CREATE_FSELF) -in=$< -out=$(BUILD)/app.oelf --eboot $@ --paid 0x3800000000000011

# param.sfo is generated from the values above, never committed
$(SFO): Makefile
	$(PKGTOOL) sfo_new $@
	$(PKGTOOL) sfo_setentry $@ APP_TYPE --type Integer --maxsize 4 --value 1
	$(PKGTOOL) sfo_setentry $@ APP_VER --type Utf8 --maxsize 8 --value '$(APP_VER)'
	$(PKGTOOL) sfo_setentry $@ ATTRIBUTE --type Integer --maxsize 4 --value 0
	$(PKGTOOL) sfo_setentry $@ CATEGORY --type Utf8 --maxsize 4 --value 'gd'
	$(PKGTOOL) sfo_setentry $@ CONTENT_ID --type Utf8 --maxsize 48 --value '$(CONTENT_ID)'
	$(PKGTOOL) sfo_setentry $@ DOWNLOAD_DATA_SIZE --type Integer --maxsize 4 --value 0
	$(PKGTOOL) sfo_setentry $@ SYSTEM_VER --type Integer --maxsize 4 --value 0
	$(PKGTOOL) sfo_setentry $@ TITLE --type Utf8 --maxsize 128 --value '$(TITLE)'
	$(PKGTOOL) sfo_setentry $@ TITLE_ID --type Utf8 --maxsize 12 --value '$(TITLE_ID)'

$(BUILD)/pkg.gp4: $(PKG_FILES)
	$(CREATE_GP4) -out $@ --content-id=$(CONTENT_ID) --files "$^"

clean:
	rm -rf $(BUILD) $(SFO)
