import unittest
from PIL import Image
from compare_selection_paint import BLUE, paint_bands

class SelectionPaintPixelTests(unittest.TestCase):
    def test_disjoint_bidi_bands_remain_disjoint(self):
        image=Image.new("RGB",(9,6),"white")
        for y in range(2,5):
            for x in [1,2,6,7]:image.putpixel((x,y),BLUE)
        self.assertEqual(paint_bands(image),[{"y":2,"height":3,"spans":[[1,3],[6,8]]}])

    def test_blank_rows_do_not_merge_separate_lines(self):
        image=Image.new("RGB",(4,5),"white")
        for y in [1,3]:image.putpixel((1,y),BLUE)
        self.assertEqual(len(paint_bands(image)),2)

    def test_antialiased_edges_do_not_count_as_solid_coverage(self):
        image=Image.new("RGB",(3,2),"white")
        image.putpixel((0,0),(128,180,228));image.putpixel((1,0),BLUE)
        self.assertEqual(paint_bands(image),[{"y":0,"height":1,"spans":[[1,2]]}])

    def test_an_empty_capture_does_not_prove_paint(self):
        self.assertEqual(paint_bands(Image.new("RGB",(4,4),"white")),[])
