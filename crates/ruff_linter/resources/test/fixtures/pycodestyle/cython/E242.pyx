# E242: tab-after-comma

# Python baseline
x = [1,	2]  # E242
y = [1, 2]

# cdef function
cdef int f(int a,	int b):  # E242
    z = [1,	2]  # E242
    return a

# cpdef function
cpdef int g(int a,	int b):  # E242
    z = [1,	2]  # E242
    return a

# cdef class
cdef class C:
    cdef int x
    cdef int y,	z  # E242
    
    def method(self):
        w = [1,	2]  # E242
        return w
