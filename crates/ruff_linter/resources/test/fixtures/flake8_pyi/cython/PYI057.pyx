# PYI057: byte-string-usage
import typing
from typing import ByteString  # PYI057
from collections.abc import ByteString as ABCByteString  # PYI057

a: typing.ByteString  # PYI057

b: ByteString

c: ABCByteString

d: bytes

# Test in cdef function
cdef void cdef_func():
    x: typing.ByteString  # PYI057

# Test in cpdef function
cpdef void cpdef_func():
    x: typing.ByteString  # PYI057

# Test in cdef class
cdef class CdefClass:
    x: typing.ByteString  # PYI057
    
    def method(self):
        y: typing.ByteString  # PYI057
