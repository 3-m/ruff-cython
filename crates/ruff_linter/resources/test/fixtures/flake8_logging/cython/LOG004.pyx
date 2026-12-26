# LOG004: logging.exception() outside except handler

import logging

logger = logging.getLogger(__name__)

# Python baseline: should fire
logging.exception("foo")  # LOG004

# Cython cpdef case: should fire
cpdef void cython_log_exception():
    logging.exception("foo")  # LOG004

# Cython cdef case: should fire
cdef void cython_cdef_log_exception():
    logging.exception("foo")  # LOG004

# In cdef class
cdef class ExceptionLogger:
    def log_error(self):
        logging.exception("error")  # LOG004

# OK: inside except handler
try:
    pass
except Exception:
    logging.exception("foo")
