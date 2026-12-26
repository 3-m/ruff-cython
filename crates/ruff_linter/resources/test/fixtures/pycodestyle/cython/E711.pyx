# E711: none-comparison
x = None
if x == None:  # E711
    pass
if x is None:
    pass


# cdef version
cdef int cdef_f(object a):
    if a == None:  # E711
        return 1
    if a is None:
        return 0
    return -1


# cpdef version
cpdef int cpdef_f(object b):
    if b == None:  # E711
        return 1
    if b is None:
        return 0
    return -1


# cdef class version
cdef class MyClass:
    def method(self, object c):
        if c == None:  # E711
            return 1
        if c is None:
            return 0
        return -1
