# E201: whitespace-after-open-bracket

# Python baseline
x = print( 1)  # E201

# cdef function
cdef int cdef_func():
    x = print( 1)  # E201
    return 0

# cpdef function
cpdef int cpdef_func():
    x = print( 1)  # E201
    return 0

# cdef class
cdef class MyClass:
    def method(self):
        x = print( 1)  # E201
    cdef int cdef_method(self):
        x = print( 1)  # E201
        return 0

# Negative case
y = print(1)
