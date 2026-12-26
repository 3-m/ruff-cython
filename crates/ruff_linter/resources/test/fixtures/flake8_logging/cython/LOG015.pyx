# LOG015: root logger calls should use a named logger

import logging

# Python baseline: should fire
logging.info("Foobar")  # LOG015

# In cdef function
cdef void log_from_cdef():
    logging.info("From cdef")  # LOG015

# Cython cpdef function
cpdef void log_from_cpdef():
    logging.info("From cpdef")  # LOG015

# In cdef class method
cdef class Logger:
    def log_it(self):
        logging.info("From cdef class")  # LOG015

# Negative case: named logger
logger = logging.getLogger(__name__)
logger.info("From named logger")

# Negative case: named logger in cdef
cdef void log_with_named():
    logger.info("Named in cdef")
