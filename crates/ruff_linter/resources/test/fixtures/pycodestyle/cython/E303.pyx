# E303: too-many-blank-lines

# Python baseline
x = 1



y = 2  # E303


z = 3

# cdef function
cdef int cdef_func():
    a = 1
    


    b = 2  # E303
    return b

# cpdef function
cpdef int cpdef_func():
    c = 1
    


    d = 2  # E303
    return d

# cdef class
cdef class MyClass:
    cdef int value
    
    def method_a(self):
        pass
    


    def method_b(self):  # E303
        pass

# Negative case
e = 1


f = 2
