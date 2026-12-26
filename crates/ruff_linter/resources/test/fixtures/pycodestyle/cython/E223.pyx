# E223: tab-before-operator

# Python baseline
x	= 1  # E223
y = 1

# cdef function
cdef int f(int a):
    z	= 2  # E223
    return a

# cpdef function
cpdef int g(int a):
    z	= 3  # E223
    return a

# cdef class
cdef class C:
    cdef int x
    
    def method(self):
        z	= 4  # E223
        return z
