import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext} from '../../../BaboonSharedRuntime'
import {In as taskadd_In, In_JsonCodec as taskadd_In_JsonCodec, In_UEBACodec as taskadd_In_UEBACodec} from './taskadd/in'
import {Out as taskadd_Out, Out_JsonCodec as taskadd_Out_JsonCodec, Out_UEBACodec as taskadd_Out_UEBACodec} from './taskadd/out'
import {In as taskarchive_In, In_JsonCodec as taskarchive_In_JsonCodec, In_UEBACodec as taskarchive_In_UEBACodec} from './taskarchive/in'
import {Out as taskarchive_Out, Out_JsonCodec as taskarchive_Out_JsonCodec, Out_UEBACodec as taskarchive_Out_UEBACodec} from './taskarchive/out'
import {In as taskcontext_In, In_JsonCodec as taskcontext_In_JsonCodec, In_UEBACodec as taskcontext_In_UEBACodec} from './taskcontext/in'
import {Out as taskcontext_Out, Out_JsonCodec as taskcontext_Out_JsonCodec, Out_UEBACodec as taskcontext_Out_UEBACodec} from './taskcontext/out'
import {In as taskdelete_In, In_JsonCodec as taskdelete_In_JsonCodec, In_UEBACodec as taskdelete_In_UEBACodec} from './taskdelete/in'
import {Out as taskdelete_Out, Out_JsonCodec as taskdelete_Out_JsonCodec, Out_UEBACodec as taskdelete_Out_UEBACodec} from './taskdelete/out'
import {In as taskhistory_In, In_JsonCodec as taskhistory_In_JsonCodec, In_UEBACodec as taskhistory_In_UEBACodec} from './taskhistory/in'
import {Out as taskhistory_Out, Out_JsonCodec as taskhistory_Out_JsonCodec, Out_UEBACodec as taskhistory_Out_UEBACodec} from './taskhistory/out'
import {In as tasklink_In, In_JsonCodec as tasklink_In_JsonCodec, In_UEBACodec as tasklink_In_UEBACodec} from './tasklink/in'
import {Out as tasklink_Out, Out_JsonCodec as tasklink_Out_JsonCodec, Out_UEBACodec as tasklink_Out_UEBACodec} from './tasklink/out'
import {In as tasklinks_In, In_JsonCodec as tasklinks_In_JsonCodec, In_UEBACodec as tasklinks_In_UEBACodec} from './tasklinks/in'
import {Out as tasklinks_Out, Out_JsonCodec as tasklinks_Out_JsonCodec, Out_UEBACodec as tasklinks_Out_UEBACodec} from './tasklinks/out'
import {In as tasklist_In, In_JsonCodec as tasklist_In_JsonCodec, In_UEBACodec as tasklist_In_UEBACodec} from './tasklist/in'
import {Out as tasklist_Out, Out_JsonCodec as tasklist_Out_JsonCodec, Out_UEBACodec as tasklist_Out_UEBACodec} from './tasklist/out'
import {In as tasklog_In, In_JsonCodec as tasklog_In_JsonCodec, In_UEBACodec as tasklog_In_UEBACodec} from './tasklog/in'
import {Out as tasklog_Out, Out_JsonCodec as tasklog_Out_JsonCodec, Out_UEBACodec as tasklog_Out_UEBACodec} from './tasklog/out'
import {In as taskmove_In, In_JsonCodec as taskmove_In_JsonCodec, In_UEBACodec as taskmove_In_UEBACodec} from './taskmove/in'
import {Out as taskmove_Out, Out_JsonCodec as taskmove_Out_JsonCodec, Out_UEBACodec as taskmove_Out_UEBACodec} from './taskmove/out'
import {In as tasknote_In, In_JsonCodec as tasknote_In_JsonCodec, In_UEBACodec as tasknote_In_UEBACodec} from './tasknote/in'
import {Out as tasknote_Out, Out_JsonCodec as tasknote_Out_JsonCodec, Out_UEBACodec as tasknote_Out_UEBACodec} from './tasknote/out'
import {In as taskprojects_In, In_JsonCodec as taskprojects_In_JsonCodec, In_UEBACodec as taskprojects_In_UEBACodec} from './taskprojects/in'
import {Out as taskprojects_Out, Out_JsonCodec as taskprojects_Out_JsonCodec, Out_UEBACodec as taskprojects_Out_UEBACodec} from './taskprojects/out'
import {In as taskread_In, In_JsonCodec as taskread_In_JsonCodec, In_UEBACodec as taskread_In_UEBACodec} from './taskread/in'
import {Out as taskread_Out, Out_JsonCodec as taskread_Out_JsonCodec, Out_UEBACodec as taskread_Out_UEBACodec} from './taskread/out'
import {In as taskreopen_In, In_JsonCodec as taskreopen_In_JsonCodec, In_UEBACodec as taskreopen_In_UEBACodec} from './taskreopen/in'
import {Out as taskreopen_Out, Out_JsonCodec as taskreopen_Out_JsonCodec, Out_UEBACodec as taskreopen_Out_UEBACodec} from './taskreopen/out'
import {In as taskshow_In, In_JsonCodec as taskshow_In_JsonCodec, In_UEBACodec as taskshow_In_UEBACodec} from './taskshow/in'
import {Out as taskshow_Out, Out_JsonCodec as taskshow_Out_JsonCodec, Out_UEBACodec as taskshow_Out_UEBACodec} from './taskshow/out'
import {In as tasktags_In, In_JsonCodec as tasktags_In_JsonCodec, In_UEBACodec as tasktags_In_UEBACodec} from './tasktags/in'
import {Out as tasktags_Out, Out_JsonCodec as tasktags_Out_JsonCodec, Out_UEBACodec as tasktags_Out_UEBACodec} from './tasktags/out'
import {In as taskunlink_In, In_JsonCodec as taskunlink_In_JsonCodec, In_UEBACodec as taskunlink_In_UEBACodec} from './taskunlink/in'
import {Out as taskunlink_Out, Out_JsonCodec as taskunlink_Out_JsonCodec, Out_UEBACodec as taskunlink_Out_UEBACodec} from './taskunlink/out'
import {In as taskupdate_In, In_JsonCodec as taskupdate_In_JsonCodec, In_UEBACodec as taskupdate_In_UEBACodec} from './taskupdate/in'
import {Out as taskupdate_Out, Out_JsonCodec as taskupdate_Out_JsonCodec, Out_UEBACodec as taskupdate_Out_UEBACodec} from './taskupdate/out'
import {In as taskupdatebulk_In, In_JsonCodec as taskupdatebulk_In_JsonCodec, In_UEBACodec as taskupdatebulk_In_UEBACodec} from './taskupdatebulk/in'
import {Out as taskupdatebulk_Out, Out_JsonCodec as taskupdatebulk_Out_JsonCodec, Out_UEBACodec as taskupdatebulk_Out_UEBACodec} from './taskupdatebulk/out'

export class TaskServiceClient {
    private readonly transportUeba: (service: string, method: string, data: Uint8Array) => Promise<Uint8Array>
    private readonly transportJson: (service: string, method: string, data: string) => Promise<string>

    constructor(transportUeba: (service: string, method: string, data: Uint8Array) => Promise<Uint8Array>, transportJson: (service: string, method: string, data: string) => Promise<string>) {
        this.transportUeba = transportUeba;
        this.transportJson = transportJson;
    }

    public async taskAdd(arg: taskadd_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<taskadd_Out> {
        const writer = new BaboonBinWriter();
        taskadd_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("TaskService", "taskAdd", writer.toBytes());
        return taskadd_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async taskAddJson(arg: taskadd_In): Promise<taskadd_Out> {
        const encoded = JSON.stringify(taskadd_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("TaskService", "taskAdd", encoded);
        return taskadd_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as taskadd_Out;
    }
    
    public async taskShow(arg: taskshow_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<taskshow_Out> {
        const writer = new BaboonBinWriter();
        taskshow_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("TaskService", "taskShow", writer.toBytes());
        return taskshow_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async taskShowJson(arg: taskshow_In): Promise<taskshow_Out> {
        const encoded = JSON.stringify(taskshow_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("TaskService", "taskShow", encoded);
        return taskshow_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as taskshow_Out;
    }
    
    public async taskContext(arg: taskcontext_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<taskcontext_Out> {
        const writer = new BaboonBinWriter();
        taskcontext_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("TaskService", "taskContext", writer.toBytes());
        return taskcontext_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async taskContextJson(arg: taskcontext_In): Promise<taskcontext_Out> {
        const encoded = JSON.stringify(taskcontext_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("TaskService", "taskContext", encoded);
        return taskcontext_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as taskcontext_Out;
    }
    
    public async taskList(arg: tasklist_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<tasklist_Out> {
        const writer = new BaboonBinWriter();
        tasklist_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("TaskService", "taskList", writer.toBytes());
        return tasklist_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async taskListJson(arg: tasklist_In): Promise<tasklist_Out> {
        const encoded = JSON.stringify(tasklist_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("TaskService", "taskList", encoded);
        return tasklist_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as tasklist_Out;
    }
    
    public async taskProjects(arg: taskprojects_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<taskprojects_Out> {
        const writer = new BaboonBinWriter();
        taskprojects_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("TaskService", "taskProjects", writer.toBytes());
        return taskprojects_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async taskProjectsJson(arg: taskprojects_In): Promise<taskprojects_Out> {
        const encoded = JSON.stringify(taskprojects_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("TaskService", "taskProjects", encoded);
        return taskprojects_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as taskprojects_Out;
    }
    
    public async taskTags(arg: tasktags_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<tasktags_Out> {
        const writer = new BaboonBinWriter();
        tasktags_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("TaskService", "taskTags", writer.toBytes());
        return tasktags_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async taskTagsJson(arg: tasktags_In): Promise<tasktags_Out> {
        const encoded = JSON.stringify(tasktags_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("TaskService", "taskTags", encoded);
        return tasktags_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as tasktags_Out;
    }
    
    public async taskUpdate(arg: taskupdate_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<taskupdate_Out> {
        const writer = new BaboonBinWriter();
        taskupdate_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("TaskService", "taskUpdate", writer.toBytes());
        return taskupdate_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async taskUpdateJson(arg: taskupdate_In): Promise<taskupdate_Out> {
        const encoded = JSON.stringify(taskupdate_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("TaskService", "taskUpdate", encoded);
        return taskupdate_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as taskupdate_Out;
    }
    
    public async taskUpdateBulk(arg: taskupdatebulk_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<taskupdatebulk_Out> {
        const writer = new BaboonBinWriter();
        taskupdatebulk_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("TaskService", "taskUpdateBulk", writer.toBytes());
        return taskupdatebulk_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async taskUpdateBulkJson(arg: taskupdatebulk_In): Promise<taskupdatebulk_Out> {
        const encoded = JSON.stringify(taskupdatebulk_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("TaskService", "taskUpdateBulk", encoded);
        return taskupdatebulk_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as taskupdatebulk_Out;
    }
    
    public async taskDelete(arg: taskdelete_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<taskdelete_Out> {
        const writer = new BaboonBinWriter();
        taskdelete_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("TaskService", "taskDelete", writer.toBytes());
        return taskdelete_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async taskDeleteJson(arg: taskdelete_In): Promise<taskdelete_Out> {
        const encoded = JSON.stringify(taskdelete_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("TaskService", "taskDelete", encoded);
        return taskdelete_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as taskdelete_Out;
    }
    
    public async taskNote(arg: tasknote_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<tasknote_Out> {
        const writer = new BaboonBinWriter();
        tasknote_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("TaskService", "taskNote", writer.toBytes());
        return tasknote_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async taskNoteJson(arg: tasknote_In): Promise<tasknote_Out> {
        const encoded = JSON.stringify(tasknote_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("TaskService", "taskNote", encoded);
        return tasknote_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as tasknote_Out;
    }
    
    public async taskLog(arg: tasklog_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<tasklog_Out> {
        const writer = new BaboonBinWriter();
        tasklog_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("TaskService", "taskLog", writer.toBytes());
        return tasklog_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async taskLogJson(arg: tasklog_In): Promise<tasklog_Out> {
        const encoded = JSON.stringify(tasklog_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("TaskService", "taskLog", encoded);
        return tasklog_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as tasklog_Out;
    }
    
    public async taskHistory(arg: taskhistory_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<taskhistory_Out> {
        const writer = new BaboonBinWriter();
        taskhistory_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("TaskService", "taskHistory", writer.toBytes());
        return taskhistory_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async taskHistoryJson(arg: taskhistory_In): Promise<taskhistory_Out> {
        const encoded = JSON.stringify(taskhistory_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("TaskService", "taskHistory", encoded);
        return taskhistory_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as taskhistory_Out;
    }
    
    public async taskMove(arg: taskmove_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<taskmove_Out> {
        const writer = new BaboonBinWriter();
        taskmove_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("TaskService", "taskMove", writer.toBytes());
        return taskmove_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async taskMoveJson(arg: taskmove_In): Promise<taskmove_Out> {
        const encoded = JSON.stringify(taskmove_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("TaskService", "taskMove", encoded);
        return taskmove_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as taskmove_Out;
    }
    
    public async taskArchive(arg: taskarchive_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<taskarchive_Out> {
        const writer = new BaboonBinWriter();
        taskarchive_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("TaskService", "taskArchive", writer.toBytes());
        return taskarchive_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async taskArchiveJson(arg: taskarchive_In): Promise<taskarchive_Out> {
        const encoded = JSON.stringify(taskarchive_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("TaskService", "taskArchive", encoded);
        return taskarchive_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as taskarchive_Out;
    }
    
    public async taskReopen(arg: taskreopen_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<taskreopen_Out> {
        const writer = new BaboonBinWriter();
        taskreopen_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("TaskService", "taskReopen", writer.toBytes());
        return taskreopen_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async taskReopenJson(arg: taskreopen_In): Promise<taskreopen_Out> {
        const encoded = JSON.stringify(taskreopen_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("TaskService", "taskReopen", encoded);
        return taskreopen_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as taskreopen_Out;
    }
    
    public async taskLink(arg: tasklink_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<tasklink_Out> {
        const writer = new BaboonBinWriter();
        tasklink_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("TaskService", "taskLink", writer.toBytes());
        return tasklink_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async taskLinkJson(arg: tasklink_In): Promise<tasklink_Out> {
        const encoded = JSON.stringify(tasklink_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("TaskService", "taskLink", encoded);
        return tasklink_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as tasklink_Out;
    }
    
    public async taskUnlink(arg: taskunlink_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<taskunlink_Out> {
        const writer = new BaboonBinWriter();
        taskunlink_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("TaskService", "taskUnlink", writer.toBytes());
        return taskunlink_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async taskUnlinkJson(arg: taskunlink_In): Promise<taskunlink_Out> {
        const encoded = JSON.stringify(taskunlink_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("TaskService", "taskUnlink", encoded);
        return taskunlink_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as taskunlink_Out;
    }
    
    public async taskLinks(arg: tasklinks_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<tasklinks_Out> {
        const writer = new BaboonBinWriter();
        tasklinks_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("TaskService", "taskLinks", writer.toBytes());
        return tasklinks_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async taskLinksJson(arg: tasklinks_In): Promise<tasklinks_Out> {
        const encoded = JSON.stringify(tasklinks_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("TaskService", "taskLinks", encoded);
        return tasklinks_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as tasklinks_Out;
    }
    
    public async taskRead(arg: taskread_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<taskread_Out> {
        const writer = new BaboonBinWriter();
        taskread_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("TaskService", "taskRead", writer.toBytes());
        return taskread_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async taskReadJson(arg: taskread_In): Promise<taskread_Out> {
        const encoded = JSON.stringify(taskread_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("TaskService", "taskRead", encoded);
        return taskread_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as taskread_Out;
    }
}