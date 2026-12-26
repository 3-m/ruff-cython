# PLE0241: duplicate-bases

# Module-level Python: should fire
class Example(list, list):  # PLE0241
    pass


# Cython: fire in cdef function body
cdef void cdef_case():
    class DefClass(list, list):  # PLE0241
        pass


# Cython: cpdef functions cannot have nested class definitions
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"


# Cython: cdef class cannot have multiple extension type bases
# not-applicable(cdef class): cython error "Only one extension type base class allowed."


# Negative case: no duplicate bases
class CorrectClass(list):
    pass
