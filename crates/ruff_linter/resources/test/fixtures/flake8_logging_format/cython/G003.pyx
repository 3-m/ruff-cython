# G003: logging-string-concat - uses + to concatenate

import logging

# Python baseline
logging.info("Part 1 " + "Part 2")  # G003

# Negative case - proper logging
logging.info("Combined message")

# cdef function
cdef void log_concat():
    logging.info("A " + "B")  # G003

# cpdef function
cpdef void cpdef_log_concat():
    logging.info("Hello " + "World")  # G003

# cdef class with methods
cdef class Logger:
    def py_method(self):
        logging.info("String " + "concat")  # G003
    
    cdef void c_method(self):
        logging.info("Log " + "message")  # G003

