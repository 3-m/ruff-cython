# Leading comment on a declaration.
cdef int counted  # trailing comment on a declaration

cdef (
    # Comment inside a cdef block header is not possible, but a comment inside
    # a grouped declarator is.
    int
) grouped

cdef:
    # Leading comment inside a cdef block.
    int width  # trailing comment inside a cdef block

    # Comment between members.
    int height

from cpython.ref cimport (  # comment after the open parenthesis
    # Leading comment on an imported name.
    Py_INCREF,
    Py_DECREF,  # trailing comment on an imported name
)

ctypedef int (*callback_t)(  # comment inside a parameter list
    void *,
)

# Comment at the end of the file.
