from ..pkg cimport Outer
from . cimport Common
from .amod cimport A
from .zmod cimport Zed  # I001


cdef void c_imports():
    from ..pkg import outer
    from . import common
    from .zmod import zed  # I001


cpdef void cp_imports():
    from ..pkg import outer
    from . import common
    from .zmod import zed  # I001


cdef class Holder:
    def method(self):
        from ..pkg import outer
        from . import common
        from .zmod import zed  # I001
