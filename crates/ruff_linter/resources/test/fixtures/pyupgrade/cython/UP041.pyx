# UP041: timeout_error_alias
# Fires on socket.timeout or asyncio.TimeoutError, suggests TimeoutError

import socket
import asyncio

# Python baseline case
try:
    pass
except socket.timeout:  # UP041
    pass

# Cython context: cdef function
cdef handle_timeout():
    try:
        pass
    except socket.timeout:  # UP041
        pass

# Cython context: cpdef function
cpdef raise_timeout():
    raise socket.timeout("timeout")  # UP041

# Cython context: cdef class with methods
cdef class TimeoutHandler:
    # cdef method
    cdef handle_cdef(self):
        try:
            pass
        except socket.timeout:  # UP041
            pass
    
    # cpdef method
    cpdef handle_cpdef(self):
        raise asyncio.TimeoutError()  # UP041
    
    # regular def method
    def handle_def(self):
        try:
            pass
        except socket.timeout:  # UP041
            pass

# Negative case: already using TimeoutError
try:
    pass
except TimeoutError:
    pass
