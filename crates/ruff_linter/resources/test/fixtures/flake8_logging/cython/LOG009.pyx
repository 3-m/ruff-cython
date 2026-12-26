# Test LOG009: undocumented-warn
# LOG009 detects use of logging.WARN constant

import logging

# Python baseline
x = logging.WARN  # LOG009

# In cdef function
cdef void set_warn_level():
    level = logging.WARN  # LOG009

# In cpdef function
cpdef void set_warn_cpdef():
    level = logging.WARN  # LOG009

# In cdef class
cdef class LogConfig:
    def __init__(self):
        self.level = logging.WARN  # LOG009

# Negative case: use logging.WARNING instead
y = logging.WARNING
