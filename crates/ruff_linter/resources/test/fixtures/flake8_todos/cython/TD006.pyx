# TD006 reads comments, so each case is marked from the line below it: a trailing marker would
# be part of the comment under test.

# Python baseline
def python_def():
    # todo(author): lowercase tag
    # ^ TD006
    pass

# Negative cases - should not be reported
x = 1  # regular comment
# TODO(author): uppercase tag

# cdef function
cdef int cdef_func():
    # todo(author): lowercase tag in cdef
    # ^ TD006
    # TODO(author): uppercase tag in cdef
    return 42

# cpdef function
cpdef int cpdef_func():
    # Todo(author): mixed case tag in cpdef
    # ^ TD006
    # TODO(author): uppercase tag in cpdef
    return 42

# cdef class
cdef class MyClass:
    # todo(author): lowercase tag in cdef class
    # ^ TD006
    # TODO(author): uppercase tag in cdef class

    cdef int value

    cdef int cdef_method(self):
        # todo(author): lowercase tag in cdef method
        # ^ TD006
        return self.value

    cpdef int cpdef_method(self):
        # todo(author): lowercase tag in cpdef method
        # ^ TD006
        return self.value
