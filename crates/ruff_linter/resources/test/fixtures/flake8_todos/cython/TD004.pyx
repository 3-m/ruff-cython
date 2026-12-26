# TD004 reads comments, so each case is marked from the line below it: a trailing marker would
# be part of the comment under test.

# Python baseline
def python_def():
    # TODO(author) no colon
    # ^ TD004
    pass

# Negative cases - should not be reported
x = 1  # regular comment
# TODO(author): has a colon
# TODO: has a colon

# cdef function
cdef int cdef_func():
    # TODO(author) no colon in cdef
    # ^ TD004
    # TODO(author): has a colon in cdef
    return 42

# cpdef function
cpdef int cpdef_func():
    # TODO(author) no colon in cpdef
    # ^ TD004
    # TODO(author): has a colon in cpdef
    return 42

# cdef class
cdef class MyClass:
    # TODO(author) no colon in cdef class
    # ^ TD004
    # TODO(author): has a colon in cdef class

    cdef int value

    cdef int cdef_method(self):
        # TODO(author) no colon in cdef method
        # ^ TD004
        return self.value

    cpdef int cpdef_method(self):
        # TODO(author) no colon in cpdef method
        # ^ TD004
        return self.value
