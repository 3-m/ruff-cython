# G004: logging-f-string - uses f-strings in logging

import logging

# Python baseline
name = "Alice"
logging.info(f"User: {name}")  # G004

# Negative case - proper logging
logging.info("User: %s", name)

# cdef function
cdef void log_fstring():
    value = 42
    logging.info(f"Value: {value}")  # G004

# cpdef function
cpdef void cpdef_log_fstring():
    data = "test"
    logging.info(f"Data: {data}")  # G004

# cdef class with methods
cdef class Logger:
    def py_method(self):
        msg = "text"
        logging.info(f"Message: {msg}")  # G004
    
    cdef void c_method(self):
        info = "info"
        logging.info(f"Info: {info}")  # G004

