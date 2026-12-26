# RUF065: logging-eager-conversion
import logging

logger = logging.getLogger(__name__)


def python_function(value):
    logger.info("%s", str(value))  # RUF065


cpdef void cython_function(object value):
    logger.warning("%s", str(value))  # RUF065


cdef void c_function(object value):
    logging.error("%s", str(value))  # RUF065


cdef class CythonClass:
    def method(self, object value):
        logger.debug("%s", str(value))  # RUF065
