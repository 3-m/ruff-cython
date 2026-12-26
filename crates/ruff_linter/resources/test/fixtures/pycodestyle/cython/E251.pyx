# E251: unexpected-spaces-around-keyword-parameter-equals

# Python baseline
print(1, end = "")  # E251
print(1, end="")

# not-applicable(cdef): a C-typed parameter default is a C declaration, not a keyword argument default
# not-applicable(cpdef): a C-typed parameter default is a C declaration, not a keyword argument default

# C-typed parameter defaults may have spaces around the `=`: no diagnostic
cdef int f(int a, int b = 5):
    return a + b

cpdef int g(int a, int b = 5):
    return a + b

# cdef class
cdef class C:
    cdef int x
    
    def method(self, a = 1):  # E251
        return a
