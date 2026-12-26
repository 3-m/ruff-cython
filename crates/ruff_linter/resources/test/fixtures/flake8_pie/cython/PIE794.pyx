# PIE794: duplicate-class-field-definition in cdef class

# Python baseline
class PyCAttributes:
    field1 = 1
    field1 = 2  # PIE794

# Negative case
class PyUnique:
    field1 = 1
    field2 = 2

# cdef class
cdef class CAttributes:
    cdef int field_c
    
    # Python-level duplicate fields
    python_field = 1
    python_field = 2  # PIE794

    def __init__(self):
        self.field_c = 0

# not-applicable(cdef): cython error "Extension type definition not allowed here"
cdef int cdef_fn():
    return 1

# not-applicable(cpdef): cython error "Extension type definition not allowed here"
cpdef int cpdef_fn():
    return 1

