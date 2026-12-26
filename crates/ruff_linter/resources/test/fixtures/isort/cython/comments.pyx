# v2 I001
# Keep this heading
from zeta cimport Z  # zeta type
import beta  # beta module
# ^ I001
# Between imports
cimport alpha  # alpha declarations
# ^ I001
import alpha  # alpha module


cdef void cdef_f():
    # Keep this heading
    import zeta  # I001
    # Between imports
    import alpha  # alpha module


cpdef void cpdef_f():
    # Keep this heading
    import zeta  # I001
    # Between imports
    import alpha  # alpha module


cdef class Comments:
    cdef void cdef_method(self):
        # Keep this heading
        import zeta  # I001
        # Between imports
        import alpha  # alpha module
