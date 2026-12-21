import { BaboonCodecContext } from '../../../BaboonSharedRuntime';
import { In as taskanswer_In } from './taskanswer/in';
import { Out as taskanswer_Out } from './taskanswer/out';
import { In as taskdecisions_In } from './taskdecisions/in';
import { Out as taskdecisions_Out } from './taskdecisions/out';
export declare class DecisionServiceClient {
    private readonly transportUeba;
    private readonly transportJson;
    constructor(transportUeba: (service: string, method: string, data: Uint8Array) => Promise<Uint8Array>, transportJson: (service: string, method: string, data: string) => Promise<string>);
    taskDecisions(arg: taskdecisions_In, ctx?: BaboonCodecContext): Promise<taskdecisions_Out>;
    taskDecisionsJson(arg: taskdecisions_In): Promise<taskdecisions_Out>;
    taskAnswer(arg: taskanswer_In, ctx?: BaboonCodecContext): Promise<taskanswer_Out>;
    taskAnswerJson(arg: taskanswer_In): Promise<taskanswer_Out>;
}
