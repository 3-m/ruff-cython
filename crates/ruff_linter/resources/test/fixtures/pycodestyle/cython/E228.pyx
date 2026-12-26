# E228: missing-whitespace-around-modulo-operator

# Python baseline
x = 5%2  # E228
y = 5 % 2

# cdef function
cdef int f(int a):
    z = 5%2  # E228
    return a

# cpdef function
cpdef int g(int a):
    z = 5%2  # E228
    return a

# cdef class
cdef class C:
    cdef int x
    
    def method(self):
        z = 5%2  # E228
        return z
