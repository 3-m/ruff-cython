# E114: indentation-with-invalid-multiple-comment

# Python baseline
if True:
    x = 1
   # E114

# cdef function
cdef int cdef_func():
    if True:
        y = 1
       # E114
    return 0

# cpdef function
cpdef int cpdef_func():
    if True:
        z = 1
       # E114
    return 0

# cdef class
cdef class MyClass:
    def method(self):
        if True:
            a = 1
           # E114
    cdef int cdef_method(self):
        if True:
            b = 1
           # E114
        return 0

# Negative case
if True:
    # fine
    x = 2
