from typing import Text

# Python baseline: typing.Text should be replaced with str
x: Text = "hello"  # UP019
def func(msg: Text) -> Text:  # UP019, UP019
    return msg

# Cython: cdef function with Text type annotation
cdef str cdef_process(msg: Text):  # UP019
    return msg.upper()

# Cython: cpdef function with Text type annotation
cpdef str cpdef_process(msg: Text):  # UP019
    return msg.upper()

# Cython: cdef class method with Text
cdef class TextProcessor:
    def process(self, msg: Text) -> Text:  # UP019, UP019
        return msg.lower()

# Should not fire: using str directly
y: str = "world"
def func2(msg: str) -> str:
    return msg
