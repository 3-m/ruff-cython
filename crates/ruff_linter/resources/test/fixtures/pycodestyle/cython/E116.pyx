# E116: unexpected-indentation-comment

# Python baseline
x = 1
    # E116

# cdef function with over-indented comment
cdef int cdef_func():
    x = 1
        # E116
    return 0

# cpdef function with over-indented comment
cpdef int cpdef_func():
    x = 1
        # E116
    return 0

# cdef class with over-indented comment
cdef class MyClass:
    x = 1
        # E116
    def method(self):
        y = 1
        # correct indentation

# Negative case
x = 1
# fine
y = 2
