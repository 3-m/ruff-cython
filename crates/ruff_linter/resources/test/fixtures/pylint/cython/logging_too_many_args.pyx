# PLE1205: logging-too-many-args

import logging

# Should fire: too many arguments for format string
try:
    pass
except Exception as e:
    logging.error("Error: %s", type(e), e)  # PLE1205

# Should not fire: correct number of arguments
try:
    pass
except Exception as e:
    logging.error("%s error: %s", type(e), e)

# Cython: cdef function case
cdef void cdef_func():
    logging.error("Error: %s", "type", "error")  # PLE1205

# Cython: cpdef function case
cpdef void cpdef_func():
    logging.error("Error: %s", "type", "error")  # PLE1205

# Cython: cdef class case
cdef class CythonClass:
    def method(self):
        logging.error("Error: %s", "type", "error")  # PLE1205
