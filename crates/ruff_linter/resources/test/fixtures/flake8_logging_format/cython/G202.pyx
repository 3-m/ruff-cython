# G202: logging-redundant-exc-info - exc_info specified with exception method

import logging

# Python baseline
try:
    pass
except Exception:
    logging.exception("Error", exc_info=True)  # G202

# Negative case - exception() without exc_info
try:
    pass
except:
    logging.exception("Error")

# cdef function
cdef void log_redundant():
    try:
        pass
    except:
        logging.exception("Err", exc_info=True)  # G202

# cpdef function
cpdef void cpdef_log_redundant():
    try:
        pass
    except:
        logging.exception("Error msg", exc_info=True)  # G202

# cdef class with methods
cdef class Logger:
    def py_method(self):
        try:
            pass
        except:
            logging.exception("Msg", exc_info=True)  # G202
    
    cdef void c_method(self):
        try:
            pass
        except:
            logging.exception("Info", exc_info=True)  # G202

