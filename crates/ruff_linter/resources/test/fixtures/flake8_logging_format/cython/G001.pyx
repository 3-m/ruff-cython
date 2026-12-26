# G001: logging-string-format - uses .format()

import logging

# Python baseline
logging.info("User: {}".format("Alice"))  # G001

# Negative case - proper logging
logging.info("User: %s", "Alice")

# cdef function
cdef void log_with_format():
    logging.info("Value: {}".format(42))  # G001

# cpdef function
cpdef void cpdef_log_format():
    logging.info("Data: {}".format(99))  # G001

# cdef class with methods
cdef class Logger:
    def py_method(self):
        logging.info("Message: {}".format("text"))  # G001
    
    cdef void c_method(self):
        logging.info("Info: {}".format("data"))  # G001

