# logging-config-insecure-listen in various contexts

import logging.config

def verify_func(data):
    return data

# Python baseline
def py_fn():
    logging.config.listen(9999)  # S612

# cdef function
cdef void c_fn():
    logging.config.listen(9999)  # S612

# cpdef function
cpdef void cp_fn():
    logging.config.listen(9999)  # S612

# cdef class with method
cdef class MyClass:
    def method(self):
        logging.config.listen(9999)  # S612

# Negative
def ok_fn():
    logging.config.listen(9999, verify=verify_func)
