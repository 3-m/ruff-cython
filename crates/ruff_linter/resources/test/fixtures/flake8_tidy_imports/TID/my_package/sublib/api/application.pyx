from ..protocol import commands  # TID252
from . import logger
from cython cimport typeof
from ..protocol cimport handlers  # TID252
from . cimport helpers

value = typeof(commands)


cdef object cdef_function():
    from ..protocol import commands  # TID252
    from . import logger
    return commands, logger


cpdef object cpdef_function():
    from ..protocol import commands  # TID252
    from . import logger
    return commands, logger


cdef class Application:
    cdef object cdef_method(self):
        from ..protocol import commands  # TID252
        from . import logger
        return commands, logger

    cpdef object cpdef_method(self):
        from ..server import example  # TID252
        return example
