from .zmod cimport Zed  # I001
from . cimport Common
from ..pkg cimport Outer
from .amod cimport A


cdef void c_imports():
    from .zmod import zed  # I001
    from . import common
    from ..pkg import outer


cpdef void cp_imports():
    from .zmod import zed  # I001
    from . import common
    from ..pkg import outer


cdef class Holder:
    def method(self):
        from .zmod import zed  # I001
        from . import common
        from ..pkg import outer
