# PYI032: any-eq-ne-annotation
from typing import Any

# Python baseline - reported
class PyClass:
    def __eq__(self, other: Any) -> bool:  # PYI032
        return True

# Cdef function - reported (rule checks methods in classes inside functions)
cdef void cdef_func():
    class LocalClass:
        def __eq__(self, other: Any) -> bool:  # PYI032
            return True

# Cpdef function - not-applicable (closures inside cpdef functions not yet supported)
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"

# Cdef class - reported
cdef class CdefClass:
    def __eq__(self, other: Any) -> bool:  # PYI032
        return True
