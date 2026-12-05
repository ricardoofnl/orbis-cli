#include "plugin_common.h"

attr_public const char *g_pluginName = "{{project_name}}";
attr_public const char *g_pluginDesc = "{{title}}";
attr_public const char *g_pluginAuth = "{{author}}";
attr_public uint32_t g_pluginVersion = 0x00000100;

attr_public int32_t plugin_load(int32_t argc, const char *argv[])
{
    (void)argc;
    (void)argv;
    return 0;
}

attr_public int32_t plugin_unload(int32_t argc, const char *argv[])
{
    (void)argc;
    (void)argv;
    return 0;
}

int32_t attr_module_hidden module_start(int64_t argc, const void *args)
{
    (void)argc;
    (void)args;
    return 0;
}

int32_t attr_module_hidden module_stop(int64_t argc, const void *args)
{
    (void)argc;
    (void)args;
    return 0;
}
