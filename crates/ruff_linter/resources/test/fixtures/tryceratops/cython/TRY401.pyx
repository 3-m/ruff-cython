# Test TRY401: verbose-log-message

import logging

logger = logging.getLogger(__name__)

def something():
    pass

def py_verbose_exception_logging():
    # Python context - should fire
    try:
        something()
    except Exception as ex:
        logger.exception(f"Found an error: {ex}")  # TRY401

# Python baseline: good
def py_good_logging():
    try:
        something()
    except Exception:
        logger.exception("error")  # silent

cdef void c_verbose_exception_logging():
    # Cython context: cdef function
    try:
        something()
    except Exception as ex:
        logger.exception(f"Found an error: {ex}")  # TRY401

cdef class CythonClass:
    def method_verbose_exception(self):
        # Cython context: cdef class method
        try:
            something()
        except Exception as ex:
            logger.exception(f"Error: {ex}")  # TRY401
    
    cdef void c_method(self):
        try:
            something()
        except Exception as ex:
            logger.exception(f"msg: {ex}")  # TRY401
    
    cpdef void cp_method(self):
        try:
            something()
        except Exception as ex:
            logger.exception(f"Found an error: {ex}")  # TRY401
