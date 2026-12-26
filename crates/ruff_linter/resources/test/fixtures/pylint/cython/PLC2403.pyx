# PLC2403: non-ascii-import-name

import os.path as łos  # PLC2403
import os.path as los  # no diagnostic

import os.path.łos  # PLC2403
import os.path.los  # no diagnostic

from os.path import łname  # PLC2403
from os.path import los_name  # no diagnostic

from os.path import łname as ascii_alias  # no diagnostic
from os.path.łos import value  # no diagnostic


def python_scope():
    import os.path as łlocal  # PLC2403
    import os.path as local  # no diagnostic


cdef void cdef_scope():
    import os.path as łlocal_cdef  # PLC2403
    import os.path as local_cdef  # no diagnostic


cpdef void cpdef_scope():
    import os.path as łlocal_cpdef  # PLC2403
    import os.path as local_cpdef  # no diagnostic


cdef class CythonClass:
    def method(self):
        import os.path as łlocal_method  # PLC2403
        import os.path as local_method  # no diagnostic
