# E273: tab-after-keyword

# Python baseline
x = True and	False  # E273
y = True and False

# cdef function
cdef int cdef_func():
    a = True and	False  # E273
    b = True and False
    return a

# cpdef function
cpdef int cpdef_func():
    c = True and	False  # E273
    d = True and False
    return c

# cdef class
cdef class MyClass:
    cdef int value
    
    def __init__(self):
        self.value = True and	False  # E273
        self.x = True and False

# Negative case
z = True and False
