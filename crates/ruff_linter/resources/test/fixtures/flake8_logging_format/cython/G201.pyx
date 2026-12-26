# G201: logging-exc-info - logging.error with exc_info=True should use logging.exception

import logging

# Python baseline
try:
    pass
except Exception:
    logging.error("Error occurred", exc_info=True)  # G201

# Negative case - using logging.exception
try:
    pass
except Exception:
    logging.exception("Error occurred")

# cdef function
cdef void log_error_exc():
    try:
        pass
    except:
        logging.error("Error", exc_info=True)  # G201

# cpdef function
cpdef void cpdef_log_error():
    try:
        pass
    except:
        logging.error("Error msg", exc_info=True)  # G201

# cdef class with methods
cdef class Logger:
    def py_method(self):
        try:
            pass
        except:
            logging.error("Msg", exc_info=True)  # G201
    
    cdef void c_method(self):
        try:
            pass
        except:
            logging.error("Info", exc_info=True)  # G201

