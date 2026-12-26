# E227: missing-whitespace-around-bitwise-or-shift-operator

# Python baseline
x = 1|2  # E227
y = 1 | 2

# cdef function
cdef int f(int a):
    z = 1|2  # E227
    return a

# cpdef function
cpdef int g(int a):
    z = 1|2  # E227
    return a

# cdef class
cdef class C:
    cdef int x
    
    def method(self):
        z = 1|2  # E227
        return z

# `&` is the address-of operator when it follows an operator, a bracket, a comma, `return` or `=`.
# No space is required after it, and it is not a bitwise and.
cdef int value = 1
cdef int *pointer = &value
address = &value
address = a & &b
call(&value)
call(&value, &value)
element = &array[0]
cast_address = <int*>&value

cdef int *return_address():
    return &value

# A binary `&` still needs its spaces.
masked = a&b  # E227
