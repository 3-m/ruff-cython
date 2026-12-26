# PLW0406: import-self

import import_self.module  # PLW0406
from import_self import module  # PLW0406
from . import module  # PLW0406

import sys  # no diagnostic


def python_scope():
    import import_self.module  # PLW0406
    import sys  # no diagnostic


cdef void cdef_scope():
    import import_self.module  # PLW0406


cpdef void cpdef_scope():
    import import_self.module  # PLW0406


cdef class CythonClass:
    def method(self):
        import import_self.module  # PLW0406


# C imports (`cimport`) use companion declarations and are not Python imports.
cimport import_self.module  # no diagnostic
