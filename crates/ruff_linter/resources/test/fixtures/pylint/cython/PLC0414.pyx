# Python imports with useless aliases - should fire
import numpy as numpy  # PLC0414
from typing import List as List  # PLC0414

# Normal imports - should not fire
import numpy as np
from typing import List

# cdef function: import with useless alias
cdef void cdef_func():
    import os as os  # PLC0414

# Python-context imports (regular module)
def python_func():
    import os as os  # PLC0414
    return os

# cpdef function: import with useless alias
cpdef cpdef_func():
    import sys as sys  # PLC0414
    return sys

# cdef class method: import with useless alias
cdef class MyClass:
    def method(self):
        import json as json  # PLC0414
        return json

# A `cimport` with a useless alias fires like an import does.
cimport cython as cython  # PLC0414
from libc.math cimport sqrt as sqrt  # PLC0414

# A `cimport` alias that renames fires nothing.
from libc.math cimport fabs as c_fabs

cdef extern from "stdio.h":
    pass
