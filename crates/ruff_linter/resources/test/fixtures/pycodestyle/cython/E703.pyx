# E703: useless-semicolon
x = 1;  # E703
y = 1


# cdef version
cdef int cdef_f():
    z = 2;  # E703
    w = 3
    return 0


# cpdef version
cpdef int cpdef_f():
    v = 4;  # E703
    u = 5
    return 0


# cdef class version
cdef class MyClass:
    def method(self):
        t = 6;  # E703
        s = 7
