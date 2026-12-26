# E241: multiple-spaces-after-comma

# Python baseline
x = [1,  2]  # E241
y = [1, 2]

# cdef function
cdef int f(int a,  int b):  # E241
    z = [1,  2]  # E241
    return a

# cpdef function
cpdef int g(int a,  int b):  # E241
    z = [1,  2]  # E241
    return a

# cdef class
cdef class C:
    cdef int x
    cdef int y,  z  # E241
    
    def method(self):
        w = [1,  2]  # E241
        return w
