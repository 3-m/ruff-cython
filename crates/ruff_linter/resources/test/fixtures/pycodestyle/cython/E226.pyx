# E226: missing-whitespace-around-arithmetic-operator

# Python baseline
x = 1+2  # E226
y = 1 + 2

# cdef function
cdef int f(int a):
    z = 1+2  # E226
    return a

# cpdef function
cpdef int g(int a):
    z = 1+2  # E226
    return a

# cdef class
cdef class C:
    cdef int x
    
    def method(self):
        z = 1+2  # E226
        return z
