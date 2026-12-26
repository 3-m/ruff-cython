"""
TRY400: Use `.exception` over `.error` inside except blocks
Cython cases for TRY400.
"""
import logging

# Python case that should fire
def python_bad():
    try:
        a = 1
    except Exception:
        logging.error("Context message here")  # TRY400

# Python baseline: good
def python_good():
    try:
        a = 1
    except Exception:
        logging.exception("Context message here")  # silent

# Cython with C-typed parameters and locals
cdef void cython_bad():
    cdef int a = 0
    try:
        a = 1
    except Exception:
        logging.error("Context message here")  # TRY400

cpdef void cpdef_bad():
    cdef int a = 0
    try:
        a = 1
    except Exception:
        logging.error("Context")  # TRY400

cdef class CythonClass:
    def bad_method(self):
        try:
            a = 1
        except Exception:
            logging.error("msg")  # TRY400
    
    cdef void c_method(self):
        cdef int a = 0
        try:
            a = 1
        except Exception:
            logging.error("msg")  # TRY400
    
    cpdef void cp_method(self):
        try:
            a = 1
        except Exception:
            logging.error("msg")  # TRY400
