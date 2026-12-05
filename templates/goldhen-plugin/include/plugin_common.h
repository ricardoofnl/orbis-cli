#pragma once

#include <stdint.h>

#define GOLDHEN_PATH "/data/GoldHEN"

#define attr_public __attribute__((visibility("default")))
#define attr_module_hidden __attribute__((weak)) __attribute__((visibility("hidden")))
