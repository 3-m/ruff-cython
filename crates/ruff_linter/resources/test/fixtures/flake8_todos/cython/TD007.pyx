# TD007 reads comments, so each case is marked from the line below it: a trailing marker would
# be part of the comment under test.

# Python baseline
def python_def():
    # TODO(author):no space
    # ^ TD007
    pass

# Negative cases - should not be reported
x = 1  # regular comment
# TODO(author): has a space

# cdef function
cdef int cdef_func():
    # TODO(author):no space in cdef
    # ^ TD007
    # TODO(author): has a space in cdef
    return 42

# cpdef function
cpdef int cpdef_func():
    # TODO(author):no space in cpdef
    # ^ TD007
    # TODO(author): has a space in cpdef
    return 42

# cdef class
cdef class MyClass:
    # TODO(author):no space in cdef class
    # ^ TD007
    # TODO(author): has a space in cdef class

    cdef int value

    cdef int cdef_method(self):
        # TODO(author):no space in cdef method
        # ^ TD007
        return self.value

    cpdef int cpdef_method(self):
        # TODO(author):no space in cpdef method
        # ^ TD007
        return self.value
