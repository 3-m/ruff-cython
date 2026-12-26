@decorator
cdef public class Rectangle ( Base ) [type RectangleType,object RectangleObject,check_size warn]: # header
 cdef int width

 property area: # property header
  """The area."""

  def __get__(self):
   return self.width

cdef extern class package.External as Local [  # option comment
 object ExternalObject,
 type ExternalType,
]

cdef class LongOptions[
    object AnExtremelyLongObjectStructureNameThatForcesTheOptionListToExpand,
    type AnExtremelyLongTypeObjectNameThatAlsoForcesTheOptionListToExpand,
]:
    pass

cdef extern from *:
    cdef class package.Decorated[object DecoratedObject]:
        @property
        cdef inline value(self):
            pass

        @value.setter
        cdef inline int value(self, int new_value) except -1:
            return 0

@cython.final
# Keep comments in the decorator gap with the definition.
cdef class DecoratedRectangle:
    pass

cdef class OwnLineCommentBeforePass:
    property x:
        # An own-line comment cannot sit on the header line, so this keeps the indented form.
        pass
