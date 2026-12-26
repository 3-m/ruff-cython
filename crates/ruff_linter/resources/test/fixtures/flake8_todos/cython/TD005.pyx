# TD005 reads comments, so each case is marked from the line below it: a trailing marker would
# be part of the comment under test.

# Python baseline
def python_def():
    # TODO(author):
    # ^ TD005
    pass

# Negative cases - should not be reported
x = 1  # regular comment
# TODO(author): has a description

# cdef function
cdef int cdef_func():
    # TODO(author):
    # ^ TD005
    # TODO(author): has a description in cdef
    return 42

# cpdef function
cpdef int cpdef_func():
    # TODO(author):
    # ^ TD005
    # TODO(author): has a description in cpdef
    return 42

# cdef class
cdef class MyClass:
    # TODO(author):
    # ^ TD005
    # TODO(author): has a description in cdef class

    cdef int value

    cdef int cdef_method(self):
        # TODO(author):
        # ^ TD005
        return self.value

    cpdef int cpdef_method(self):
        # TODO(author):
        # ^ TD005
        return self.value
