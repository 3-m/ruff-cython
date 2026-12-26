# G002: logging-percent-format - uses % formatting

import logging

# Python baseline
logging.info("User: %s" % "Alice")  # G002

# Negative case - proper logging
logging.info("User: %s", "Alice")

# cdef function
cdef void log_percent():
    logging.info("Value: %d" % 42)  # G002

# cpdef function
cpdef void cpdef_log_percent():
    logging.info("Data: %s" % "value")  # G002

# cdef class with methods
cdef class Logger:
    def py_method(self):
        logging.info("Message: %s" % "text")  # G002
    
    cdef void c_method(self):
        logging.info("Info: %d" % 100)  # G002

