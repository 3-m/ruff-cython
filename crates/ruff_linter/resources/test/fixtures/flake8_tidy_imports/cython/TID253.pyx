# Test TID253: banned module-level imports
# not-applicable(cdef, cpdef, cdef class): rule scope "Checks for module-level imports that should instead be imported lazily"

import os  # TID253
from os import path  # TID253


def safe_func():
    # Nested imports are not checked
    import os
    return os



