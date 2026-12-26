# E502: redundant-backslash
x = (1 + \
     # ^ E502
     2)
y = 1 + \
    2


# cdef version
cdef int cdef_f():
    z = (3 + \
         # ^ E502
         4)
    w = 5 + \
        6


# cpdef version
cpdef int cpdef_f():
    v = (7 + \
         # ^ E502
         8)
    u = 9 + \
        10


# cdef class version
cdef class MyClass:
    def method(self):
        t = (11 + \
             # ^ E502
             12)
        s = 13 + \
            14
