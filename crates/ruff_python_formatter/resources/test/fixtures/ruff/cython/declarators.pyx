# Function pointers: the grouping parentheses around `*name` are what make this
# a pointer to a function rather than a function returning a pointer.
cdef int (*callback)(int, double)
cdef void (*handler)(void *)
cdef int (*noargs)()

# An exception specification and GIL annotations belong to the declarator.
cdef int (*may_raise)(int) except -1
cdef int (*check_errno)(int) except? -1
cdef int (*always_check)(int) except *
cdef void (*release)(int) nogil
cdef void (*release_after)(int) noexcept nogil
cdef void (*acquire)(int) with gil

# Pointer-to-pointer and arrays of pointers.
cdef int **table
cdef int *entries[8]
cdef int (*rows)[8]

# A reference declarator (C++).
cdef int &alias
cdef const int &const_alias

# Trailing `const` on a member function pointer.
cdef int (*observe)(int) const
