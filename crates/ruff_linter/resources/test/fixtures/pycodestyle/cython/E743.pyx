# E743: ambiguous-function-name
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"

# Python baseline
def l():  # E743
    pass

# Negative case
def m():
    pass

# cdef function with ambiguous name in nested def
cdef void cdef_container():
    def l():  # E743
        pass

# cdef class with def methods that have ambiguous names
cdef class C:
    def l(self):  # E743
        pass
    
    def O(self):  # E743
        pass
