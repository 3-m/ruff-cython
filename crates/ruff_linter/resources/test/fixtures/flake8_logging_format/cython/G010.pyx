# G010: logging-warn - uses logging.warn instead of logging.warning

import logging

# Python baseline
logging.warn("Warning message")  # G010

# Negative case - proper logging
logging.warning("Warning message")

# cdef function
cdef void log_warn():
    logging.warn("Warning in cdef")  # G010

# cpdef function
cpdef void cpdef_log_warn():
    logging.warn("cpdef warning")  # G010

# cdef class with methods
cdef class Logger:
    def py_method(self):
        logging.warn("py method warning")  # G010
    
    cdef void c_method(self):
        logging.warn("c method warning")  # G010

