# Test LOG001: direct-logger-instantiation
import logging

# Python baseline: direct instantiation
logger = logging.Logger(__name__)  # LOG001

# In cdef function
cdef void make_logger():
    logger = logging.Logger("test")  # LOG001

# In cpdef function
cpdef void make_logger_cpdef():
    logger = logging.Logger("cpdef")  # LOG001

# In cdef class
cdef class LoggerClass:
    def __init__(self):
        self.logger = logging.Logger(__name__)  # LOG001

# Negative case: using getLogger
good_logger = logging.getLogger(__name__)
