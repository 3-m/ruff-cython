# Test LOG014: exc-info-outside-except-handler
import logging

logger = logging.getLogger(__name__)

# Python baseline: should fire
logger.error("error", exc_info=True)  # LOG014

# In cdef function - should fire
cdef void log_error():
    logger.error("bad", exc_info=True)  # LOG014

# In cpdef function
cpdef void log_error_cpdef():
    logger.error("bad2", exc_info=True)  # LOG014

# In cdef class
cdef class ErrorLogger:
    def log_it(self):
        logger.error("error", exc_info=True)  # LOG014

# Negative case - inside except handler
try:
    pass
except:
    logger.error("caught", exc_info=True)
