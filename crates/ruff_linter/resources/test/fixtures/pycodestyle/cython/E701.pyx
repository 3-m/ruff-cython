# E701: multiple-statements-on-one-line-colon
if True: x = 1  # E701
if True:
    y = 1


# cdef version
cdef int cdef_f():
    if True: z = 2  # E701
    if True:
        w = 3
    return 0


# cpdef version
cpdef int cpdef_f():
    if True: v = 4  # E701
    if True:
        u = 5
    return 0


# cdef class version
cdef class MyClass:
    def method(self):
        if True: t = 6  # E701
        if True:
            s = 7
