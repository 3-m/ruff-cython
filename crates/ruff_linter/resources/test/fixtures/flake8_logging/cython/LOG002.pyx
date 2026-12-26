# Test LOG002: invalid-get-logger-argument
# LOG002 detects __file__ or __cached__ passed to logging.getLogger()

import logging

# Python baseline: __file__
logging.getLogger(__file__)  # LOG002

# In cdef function
cdef void get_logger_bad_file():
    logger = logging.getLogger(__file__)  # LOG002

# In cpdef function
cpdef void get_logger_bad_cpdef():
    logger = logging.getLogger(__file__)  # LOG002

# In cdef class
cdef class LogClass:
    def __init__(self):
        self.logger = logging.getLogger(__file__)  # LOG002

# Negative case
logging.getLogger(__name__)
