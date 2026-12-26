# E702: multiple-statements-on-one-line-semicolon
x = 1; y = 2  # E702
z = 3


# cdef version
cdef int cdef_f():
    a = 4; b = 5  # E702
    c = 6
    return 0


# cpdef version
cpdef int cpdef_f():
    d = 7; e = 8  # E702
    f = 9
    return 0


# cdef class version
cdef class MyClass:
    def method(self):
        g = 10; h = 11  # E702
        i = 12
