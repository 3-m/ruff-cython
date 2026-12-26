# Import private name (should fire)
from os import _exit

from sys import _getframe  # PLC2701

cdef void use_private():
    from json import _make_encoder  # PLC2701

cpdef cpdef_func():
    from urllib import _utils  # PLC2701

cdef class MyClass:
    def method(self):
        from socket import _GLOBAL_DEFAULT_TIMEOUT  # PLC2701
