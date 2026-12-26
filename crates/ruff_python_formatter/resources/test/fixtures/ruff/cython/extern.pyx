# A header name is a string and may contain a colon of its own.
cdef extern from "c:/vendor/api.h":  # vendored, do not edit
    int api_version


cdef extern from "resource.h" namespace "vendor::detail" nogil:
    ctypedef void *handle_t

    handle_t open_resource(const char *name) except -1
    void close_resource(handle_t handle)

    # Members of an extern block need no `cdef`, and may not parse outside one.
    int bcmp(char *, char *)


# The Pyrex-era spelling of the same construct.
cdef import from "legacy.h":
    int old_style


# `from *` names things that live in no header, usually because the block below defines them.
cdef extern from *:
    """
    /* Copied into the generated C unchanged, including this comment
       and its   odd    spacing. */
    #define READ(p) ((p)->value)
    """
    int READ(void *p)


cdef extern from * nogil:
    """
    static int noop(void) { return 0; }
    """
    int noop()


cdef extern from "empty.h":
    pass
