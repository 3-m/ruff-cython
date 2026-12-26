# `cimport` is an import, not code, so the plain `import` below is still at the top of
# the file and must not be reported as E402.
cimport cython
from libc.math cimport sin, cos

import os
from collections import OrderedDict

# E401 checks Python `import` statements only; `cimport a, b` is not reported.
import sys, io  # E401
cimport libc.math, libc.stdio

cdef int counter = 0

# E402: a `cdef` declaration is executable module state, like an annotated assignment in
# Python, so imports after it are genuinely out of place.
import json  # E402
