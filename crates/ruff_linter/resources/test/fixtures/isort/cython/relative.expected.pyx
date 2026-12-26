from ..base cimport Base
from ..common cimport Common
from .amod cimport A
from .zmod cimport Zed  # I001


# `cimport` is only allowed at module level, so the nested cases use `import`.
cdef void cdef_f():
    from ..base import Base
    from ..common import Common
    from .amod import A
    from .zmod import Zed  # I001


cpdef void cpdef_f():
    from ..base import Base
    from .zmod import Zed  # I001


cdef class Relative:
    cdef void cdef_method(self):
        from ..base import Base
        from .zmod import Zed  # I001
