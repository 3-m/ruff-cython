# E742: ambiguous-class-name
# not-applicable(cdef): cython error "Extension type definition not allowed here"
# not-applicable(cpdef): cython error "Extension type definition not allowed here"

# Python baseline
class I:  # E742
    pass

# Negative case
class J:
    pass

# At module level, cdef class with ambiguous name
cdef class l:  # E742
    pass

# Another module-level cdef class with ambiguous name
cdef class O:  # E742
    pass
