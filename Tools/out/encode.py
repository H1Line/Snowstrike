import bpy as b
from pathlib import Path
src=Path(__file__).parent/'Throw.avi'
sc=b.context.scene
sc.render.fps=60
sc.render.fps_base=1
ed=sc.sequence_editor_create()
movie=ed.strips.new_movie("Throw",str(src),1,1)
audio=ed.strips.new_sound("Exchange",str(src),2,1)
sc.frame_start=1
sc.frame_end=movie.frame_final_duration
sc.render.resolution_percentage=100
sc.render.resolution_x=1152
sc.render.resolution_y=648
sc.view_settings.view_transform='Standard'
sc.render.image_settings.media_type='VIDEO'
sc.render.image_settings.file_format='FFMPEG'
sc.render.ffmpeg.format='MPEG4'
sc.render.ffmpeg.codec='H264'
sc.render.ffmpeg.audio_codec='AAC'
sc.render.ffmpeg.constant_rate_factor='HIGH'
sc.render.filepath=str(src.parents[2]/'Build'/'Throw.mp4')
b.ops.render.render(animation=True)