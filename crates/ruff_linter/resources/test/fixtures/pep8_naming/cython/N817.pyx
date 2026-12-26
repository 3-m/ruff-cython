# N817: CamelCase imported as acronym - should fire on both Python and Cython imports

import mod.CaMel as CM  # N817
from mod import CamelCase as CC  # N817

# Case where it should not fire (casing is not all-caps or not an acronym)
from example import MyClassName as My
from example import MyClassName

# cdef function with actual acronym (should fire but doesn't in Cython)
cdef void test_cdef():
    import mod.CaMel as CM  # N817
    pass

# cpdef function with actual acronym (should fire but doesn't in Cython)
cpdef void test_cpdef():
    from mod import CamelCase as CC  # N817
    pass

# cdef class method with actual acronym (should fire but doesn't in Cython)
cdef class TestClass:
    def test_method(self):
        from mod import CamelCase as CC  # N817
        pass
