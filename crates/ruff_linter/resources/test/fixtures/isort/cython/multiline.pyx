from zeta cimport (  # I001
    Zed,
    Alpha,
    Beta,
)
from alpha cimport (
    C,
    A,
    B,
)
import zeta, alpha  # I001


cdef void c_imports():
    from zeta import (  # I001
        Zed,
        Alpha,
    )
    import alpha


cpdef void cp_imports():
    from zeta import (  # I001
        Zed,
        Alpha,
    )
    import alpha


cdef class Holder:
    def method(self):
        from zeta import (  # I001
            Zed,
            Alpha,
        )
        import alpha
