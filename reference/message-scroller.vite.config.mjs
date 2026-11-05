import {mergeConfig} from 'vite';
import path from 'node:path';
import base from './vite.config.mjs';
export default mergeConfig(base,{resolve:{alias:{'@shadcn/react/message-scroller':path.resolve(import.meta.dirname,'../upstream/shadcn-react-0.3.1/src/message-scroller/index.ts')}}});
