# PLE1206: logging-too-few-args

import logging

# Should fire: too few arguments for format string
try:
    pass
except Exception as e:
    logging.error("%s error occurred: %s", e)  # PLE1206

# Should not fire: correct number of arguments
try:
    pass
except Exception as e:
    logging.error("%s error occurred: %s", type(e), e)

# Cython: cdef function case
cdef void cdef_func():
    logging.error("%s error: %s", "error")  # PLE1206

# Cython: cpdef function case
cpdef void cpdef_func():
    logging.error("%s error: %s", "error")  # PLE1206

# Cython: cdef class case
cdef class CythonClass:
    def method(self):
        logging.error("%s error: %s", "error")  # PLE1206
