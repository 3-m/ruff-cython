# E203: whitespace-before-punctuation

# Python baseline
x, y = 1, 2
z, w = y , x  # E203

# cdef function
cdef int cdef_func():
    a, b = 1, 2
    c, d = b , a  # E203
    return 0

# cpdef function
cpdef int cpdef_func():
    e, f = 1, 2
    g, h = f , e  # E203
    return 0

# cdef class
cdef class MyClass:
    def method(self):
        i, j = 1, 2
        k, l = j , i  # E203
    cdef int cdef_method(self):
        m, n = 1, 2
        o, p = n , m  # E203
        return 0

# Negative case
x, y = y, x
