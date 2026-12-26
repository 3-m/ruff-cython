# E211: whitespace-before-parameters

# Python baseline
print (1)  # E211

# cdef function call with space before paren
cdef int cdef_func():
    print (1)  # E211
    return 0

# cpdef function call with space before paren
cpdef int cpdef_func():
    print (2)  # E211
    return 0

# cdef class
cdef class MyClass:
    def method (self):  # E211
        pass
    
    def call_with_space(self):
        print (3)  # E211

# Negative case
print(1)
