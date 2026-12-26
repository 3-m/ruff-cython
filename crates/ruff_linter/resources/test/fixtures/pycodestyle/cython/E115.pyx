# E115: no-indented-block-comment

# Python baseline
if True:
# E115
    x = 1

# cdef function
cdef int cdef_func():
    if True:
# E115
        y = 1
    return 0

# cpdef function
cpdef int cpdef_func():
    if True:
# E115
        z = 1
    return 0

# cdef class
cdef class MyClass:
    def method(self):
        if True:
# E115
            a = 1
    cdef int cdef_method(self):
        if True:
# E115
            b = 1
        return 0

# Negative case
if True:
    # fine
    x = 2
