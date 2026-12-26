# ssl-with-bad-defaults in various contexts

import ssl

# Python baseline
def py_fn(ssl_version=ssl.PROTOCOL_SSLv2):  # S503
    pass

# cdef function
cdef c_fn(ssl_version=ssl.PROTOCOL_SSLv2):  # S503
    pass

# cpdef function
cpdef cp_fn(int n, ssl_version=ssl.PROTOCOL_TLSv1):  # S503
    pass

# cdef class with methods
cdef class MyClass:
    def method(self, ssl_version=ssl.PROTOCOL_SSLv3):  # S503
        pass

    cdef c_method(self, ssl_version=ssl.PROTOCOL_TLSv1_1):  # S503
        pass

    cpdef cp_method(self, ssl_version=ssl.PROTOCOL_SSLv2):  # S503
        pass

# Negative
cdef ok_c_fn(ssl_version=ssl.PROTOCOL_TLSv1_2):
    pass
