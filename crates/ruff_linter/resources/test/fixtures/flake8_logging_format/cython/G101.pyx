# G101: logging-extra-attr-clash - logger.extra attribute conflicts

import logging

# Python baseline
logger = logging.getLogger("test")
logger.info("Message", extra=dict(exc_info="value"))  # G101

# Negative case - no conflict
logger.info("Message", extra=dict(user="Alice"))

# cdef function
cdef void log_extra_clash():
    logger.info("Msg", extra=dict(exc_info="val"))  # G101

# cpdef function
cpdef void cpdef_log_extra():
    logger.info("Data", extra=dict(exc_info="x"))  # G101

# cdef class with methods
cdef class Logger:
    def py_method(self):
        logger.info("Msg", extra=dict(exc_info="y"))  # G101
    
    cdef void c_method(self):
        logger.info("Info", extra=dict(exc_info="z"))  # G101

