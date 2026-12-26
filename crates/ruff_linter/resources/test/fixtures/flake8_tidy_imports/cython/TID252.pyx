# Test TID252: relative imports (cython)

# Module-level relative import (parents level) - reported
from .. import sibling  # TID252


# Python baseline - def function
def python_func():
    from .. import parent  # TID252
    return parent


# Negative case - absolute import, no report
from mymodule import sibling


# cdef function with relative import - reported
cdef void cdef_func():
    from .. import parent  # TID252


# cpdef function with relative import - reported
cpdef cpdef_func():
    from .. import parent  # TID252
    return parent


# cdef class with methods using relative imports - reported in methods
cdef class CythonClass:
    def def_method(self):
        from .. import parent  # TID252
    
    cdef void cdef_method(self):
        from .. import parent  # TID252
    
    cpdef void cpdef_method(self):
        from .. import parent  # TID252



