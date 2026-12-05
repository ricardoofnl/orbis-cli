[project]
name = "{{project_name}}"
kind = "goldhen-plugin"
title = "{{title}}"
version = "{{version}}"
author = "{{author}}"

[build]
sources = ["source/main.c"]
includes = ["include"]
libs = ["SceLibcInternal", "GoldHEN_Hook", "kernel", "SceSysmodule"]
flags = []
