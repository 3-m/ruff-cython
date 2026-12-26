# PYI025: unaliased-collections-abc-set-import

# Python baseline - reported
def py_func():
    from collections.abc import Set  # PYI025
    return Set

# Cdef function - reported
cdef object cdef_func():
    from collections.abc import Set  # PYI025
    return Set

# Cpdef function - reported
cpdef object cpdef_func():
    from collections.abc import Container, Set  # PYI025
    return Set, Container

# Cdef class - reported in methods
cdef class Holder:
    def method(self):
        from collections.abc import Set  # PYI025
        return Set

    cdef object c_method(self):
        from collections.abc import Set  # PYI025
        return Set

# Module-level - reported
from collections.abc import Set  # PYI025

# Negative case: the alias is already in place
def aliased():
    from collections.abc import Set as AbstractSet
    return AbstractSet
