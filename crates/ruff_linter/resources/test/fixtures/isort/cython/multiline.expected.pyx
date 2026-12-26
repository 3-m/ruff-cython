from alpha cimport (
    A,
    B,
    C,
)
from zeta cimport (  # I001
    Alpha,
    Beta,
    Zed,
)

import alpha
import zeta  # I001


cdef void c_imports():
    import alpha
    from zeta import (  # I001
        Alpha,
        Zed,
    )


cpdef void cp_imports():
    import alpha
    from zeta import (  # I001
        Alpha,
        Zed,
    )


cdef class Holder:
    def method(self):
        import alpha
        from zeta import (  # I001
            Alpha,
            Zed,
        )
