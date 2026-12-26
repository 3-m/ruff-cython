from .zmod cimport Zed  # I001
from ..common cimport Common
from .amod cimport A
from ..base cimport Base


# `cimport` is only allowed at module level, so the nested cases use `import`.
cdef void cdef_f():
    from .zmod import Zed  # I001
    from ..common import Common
    from .amod import A
    from ..base import Base


cpdef void cpdef_f():
    from .zmod import Zed  # I001
    from ..base import Base


cdef class Relative:
    cdef void cdef_method(self):
        from .zmod import Zed  # I001
        from ..base import Base
