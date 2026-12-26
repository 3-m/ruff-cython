# The pyupgrade rules that are enabled for Cython, each applied to a construct that only
# Cython can spell. Every fix here was checked by compiling the result with Cython itself.

from libc.stdlib cimport malloc

cdef extern from "math.h":
    double sqrt(double x)


# UP004: `object` is as redundant a base in Cython as it is in Python.
class Plain(object):  # UP004
    pass


# UP039: the empty parentheses carry no meaning here either.
class Empty():  # UP039
    pass


# UP050: `metaclass=type` restates the default.
class Meta(metaclass=type):  # UP050
    pass


# Cython distinguishes Unicode literals from unprefixed strings during C string coercion.
ustring = u'text'

# UP025 must leave Cython's `ru`/`ur` prefixes alone: Python 3 dropped them, so there is no
# Python rule about them to apply, and rewriting one would change the escape handling.
raw_unicode_1 = ur'\d+'
raw_unicode_2 = ru'\d+'


# UP018: the literal is already the value the call would build.
native_str = str('plain')  # UP018
native_int = int(0)  # UP018

# UP012: the bytes literal spells the encoded form directly.
encoded = u'text'.encode('utf-8')  # UP012

# UP003: `type(...)` of a literal names a builtin.
primitive = type('')  # UP003


# UP034: Cython's cast syntax puts parentheses next to parentheses, so the rule has to
# distinguish a cast's own parentheses from a redundant pair around its operand.
cdef int extraneous = ((1))  # UP034
cdef unsigned char cast_operand = <unsigned char>((<unsigned char>-1))  # UP034


# UP048: `while 1` and `while True` generate the same C loop.
cdef int countdown():
    cdef int n = 3
    while 1:  # UP048
        n -= 1
        if n == 0:
            return n
    return n


# UP030 and UP031 and UP032: string formatting over Cython expressions.
cdef int value = 7
positional = '{0}'.format(value)  # UP030, UP032
printf_style = '%s' % value  # UP031
concatenated = 'value: ' + str(value)


# UP011: the parentheses on the decorator are redundant.
from functools import lru_cache


@lru_cache()  # UP011
def cached():
    return 1


# UP015: "r" is the default mode.
def read(path):
    with open(path, "r") as f:  # UP015
        return f.read()


# UP005: the deprecated unittest aliases are spelled the same in Cython.
import unittest


class Case(unittest.TestCase):
    def runTest(self):
        self.assertEquals(1, 1)  # UP005


# UP021 and UP022: subprocess keyword modernisation.
import subprocess


def run():
    subprocess.run(['ls'], universal_newlines=True)  # UP021
    subprocess.run(['ls'], stdout=subprocess.PIPE, stderr=subprocess.PIPE)  # UP022


# UP008 inside a Python class in a Cython file.
class Base:
    def method(self):
        return 1


class Derived(Base):
    def method(self):
        return super(Derived, self).method()  # UP008


# UP008 inside a `cdef class`. Zero-argument `super()` works in an extension type body just as
# it does in a Python class body, so the explicit arguments are as redundant here as there.
cdef class CBase:
    def method(self):
        return 1


cdef class CDerived(CBase):
    def method(self):
        return super(CDerived, self).method()  # UP008

    cpdef int cp_method(self):
        return 2
