cimport numpy
cimport numpy as np
cimport a.b.c
cimport a.b.c as abc

from libc.stdint cimport int32_t
from libc.stdint cimport int32_t, uint64_t
from libc.math cimport sin as c_sin
from cpython.ref cimport (
    Py_INCREF,
    Py_DECREF,
)
from . cimport sibling
from .. cimport parent

include "shared.pxi"
include "other/shared.pxi"

# An empty line separates a `cimport` from the code after it, as for an `import`.
cimport cython
size = 1
from libc.math cimport cos
# leading comment
from libc.math cimport tan
