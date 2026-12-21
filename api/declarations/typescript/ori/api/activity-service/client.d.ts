import { BaboonCodecContext } from '../../../BaboonSharedRuntime';
import { In as recap_In } from './recap/in';
import { Out as recap_Out } from './recap/out';
import { In as timeline_In } from './timeline/in';
import { Out as timeline_Out } from './timeline/out';
export declare class ActivityServiceClient {
    private readonly transportUeba;
    private readonly transportJson;
    constructor(transportUeba: (service: string, method: string, data: Uint8Array) => Promise<Uint8Array>, transportJson: (service: string, method: string, data: string) => Promise<string>);
    recap(arg: recap_In, ctx?: BaboonCodecContext): Promise<recap_Out>;
    recapJson(arg: recap_In): Promise<recap_Out>;
    timeline(arg: timeline_In, ctx?: BaboonCodecContext): Promise<timeline_Out>;
    timelineJson(arg: timeline_In): Promise<timeline_Out>;
}
