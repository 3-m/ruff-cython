# LOG007: exception without exc_info (explicit False)

import logging

logger = logging.getLogger(__name__)

# Python baseline: should fire
logger.exception("foo", exc_info=False)  # LOG007

# Cython cpdef case: should fire
cpdef void cython_log_exception():
    logger.exception("foo", exc_info=False)  # LOG007

# Cython cdef case
cdef void cython_cdef_log_exception():
    logger.exception("foo", exc_info=False)  # LOG007

# In cdef class - no exception method
cdef class LoggerCls:
    def log_it(self):
        logger.exception("msg", exc_info=False)  # LOG007

# OK: no exc_info argument
logger.exception("foo")

# OK: exc_info=True
logger.exception("foo", exc_info=True)
