# E222: multiple-spaces-after-operator

# Python baseline
x =  1  # E222
y = 1

# cdef function
cdef int f(int a):
    z =  2  # E222
    return a

# cpdef function
cpdef int g(int a):
    z =  3  # E222
    return a

# cdef class
cdef class C:
    cdef int x
    
    def method(self):
        z =  4  # E222
        return z
