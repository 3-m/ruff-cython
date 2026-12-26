# W391: too-many-newlines-at-end-of-file
# not-applicable(cdef, cpdef, cdef class): rule scope "Checks for files with multiple trailing blank lines."

# Python baseline
x = 1


y = 1

# cdef function
cdef cdef_func(int a):
    pass

# cpdef function
cpdef cpdef_func(int b):
    pass

# cdef class
cdef class MyClass:
    cdef int value
    
    cdef cdef_method(self):
        pass
    
    cpdef cpdef_method(self):
        pass
    
    def python_method(self):
        pass

# Negative case ends here - this file has trailing newlines
def negative_func():
    pass
# v W391




