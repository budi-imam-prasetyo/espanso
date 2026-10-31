/* Regression coverage for both dynamic key arrays. Run with AddressSanitizer.
 * Xlib wrappers keep this deterministic and independent of a desktop session.
 */
#include "xdo.c"
#include <assert.h>
#include <stdlib.h>
#include <string.h>

static int fail_reallocation;
void *__real_realloc(void *, size_t);
void *__wrap_realloc(void *pointer, size_t size) {
    if (fail_reallocation)
        return NULL;
    return __real_realloc(pointer, size);
}

XModifierKeymap *__wrap_XGetModifierMapping(Display *display) {
    (void)display;
    XModifierKeymap *map = calloc(1, sizeof(*map));
    assert(map);
    map->max_keypermod = 2;
    map->modifiermap = malloc(16 * sizeof(KeyCode));
    assert(map->modifiermap);
    for (int i = 0; i < 16; ++i)
        map->modifiermap[i] = i + 8;
    return map;
}

int __wrap_XQueryKeymap(Display *display, char keys[32]) {
    (void)display;
    memset(keys, 0xff, 32);
    return 1;
}

int __wrap_XFreeModifiermap(XModifierKeymap *map) {
    free(map->modifiermap);
    free(map);
    return 1;
}

int main(int argc, char **argv) {
    assert(argc == 2);
    xdo_t context = {0};
    charcodemap_t *keys = NULL;
    int count = 0;
    if (!strcmp(argv[1], "modifiers-oom") || !strcmp(argv[1], "sequence-oom")) {
        fail_reallocation = 1;
        if (!strcmp(argv[1], "modifiers-oom")) {
            assert(xdo_get_active_modifiers(&context, &keys, &count) ==
                   XDO_ERROR);
        } else {
            assert(!_xdo_send_keysequence_window_to_keycode_list(
                &context, "008+009+010+011+012+013+014+015+016+017", &keys,
                &count));
        }
        assert(keys == NULL);
        assert(count == 0);
        return 0;
    }
    if (!strcmp(argv[1], "modifiers")) {
        assert(xdo_get_active_modifiers(&context, &keys, &count) ==
               XDO_SUCCESS);
        assert(count == 16);
        for (int i = 0; i < count; ++i)
            assert(keys[i].code == i + 8);
    } else {
        assert(!strcmp(argv[1], "sequence"));
        assert(_xdo_send_keysequence_window_to_keycode_list(
            &context,
            "008+009+010+011+012+013+014+015+016+017+018+019+020+021+022+023",
            &keys, &count));
        assert(count == 16);
        for (int i = 0; i < count; ++i)
            assert(keys[i].code == i + 8);
    }
    free(keys);
    return 0;
}
