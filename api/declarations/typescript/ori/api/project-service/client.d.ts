import { BaboonCodecContext } from '../../../BaboonSharedRuntime';
import { In as projectadd_In } from './projectadd/in';
import { Out as projectadd_Out } from './projectadd/out';
import { In as projectlist_In } from './projectlist/in';
import { Out as projectlist_Out } from './projectlist/out';
import { In as projectremove_In } from './projectremove/in';
import { Out as projectremove_Out } from './projectremove/out';
import { In as projectresolve_In } from './projectresolve/in';
import { Out as projectresolve_Out } from './projectresolve/out';
import { In as projectstatus_In } from './projectstatus/in';
import { Out as projectstatus_Out } from './projectstatus/out';
export declare class ProjectServiceClient {
    private readonly transportUeba;
    private readonly transportJson;
    constructor(transportUeba: (service: string, method: string, data: Uint8Array) => Promise<Uint8Array>, transportJson: (service: string, method: string, data: string) => Promise<string>);
    projectAdd(arg: projectadd_In, ctx?: BaboonCodecContext): Promise<projectadd_Out>;
    projectAddJson(arg: projectadd_In): Promise<projectadd_Out>;
    projectRemove(arg: projectremove_In, ctx?: BaboonCodecContext): Promise<projectremove_Out>;
    projectRemoveJson(arg: projectremove_In): Promise<projectremove_Out>;
    projectResolve(arg: projectresolve_In, ctx?: BaboonCodecContext): Promise<projectresolve_Out>;
    projectResolveJson(arg: projectresolve_In): Promise<projectresolve_Out>;
    projectList(arg: projectlist_In, ctx?: BaboonCodecContext): Promise<projectlist_Out>;
    projectListJson(arg: projectlist_In): Promise<projectlist_Out>;
    projectStatus(arg: projectstatus_In, ctx?: BaboonCodecContext): Promise<projectstatus_Out>;
    projectStatusJson(arg: projectstatus_In): Promise<projectstatus_Out>;
}
