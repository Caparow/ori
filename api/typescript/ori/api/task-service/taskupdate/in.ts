import {type BaboonGeneratedLatest} from '../../../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../../../BaboonSharedRuntime'
import {Author, Author_JsonCodec, Author_UEBACodec} from '../../Author'
import {TextChange, TextChange_JsonCodec, TextChange_UEBACodec} from '../../TextChange'

export class In implements BaboonGeneratedLatest {
    private readonly _lens: TextChange | undefined;
    private readonly _verdict: TextChange | undefined;
    private readonly _revisionReviewed: TextChange | undefined;
    private readonly _addTags: Array<string> | undefined;
    private readonly _acceptance: string | undefined;
    private readonly _affected: string | undefined;
    private readonly _artifact: string | undefined;
    private readonly _artifactOwner: string | undefined;
    private readonly _artifactRevision: bigint | undefined;
    private readonly _assignee: TextChange | undefined;
    private readonly _author: Author;
    private readonly _blocking: boolean | undefined;
    private readonly _desc: string | undefined;
    private readonly _disposition: string | undefined;
    private readonly _evidence: string | undefined;
    private readonly _findingStatus: string | undefined;
    private readonly _ifRevision: bigint | undefined;
    private readonly _next: TextChange | undefined;
    private readonly _options: Array<string> | undefined;
    private readonly _position: TextChange | undefined;
    private readonly _prUrl: TextChange | undefined;
    private readonly _project: string;
    private readonly _reason: string | undefined;
    private readonly _removeTags: Array<string> | undefined;
    private readonly _requestKey: string | undefined;
    private readonly _severity: string | undefined;
    private readonly _status: string | undefined;
    private readonly _tags: Array<string> | undefined;
    private readonly _task: string;
    private readonly _title: string | undefined;
    private readonly _workingRevision: string | undefined;

    constructor(lens: TextChange | undefined, verdict: TextChange | undefined, revisionReviewed: TextChange | undefined, addTags: Array<string> | undefined, acceptance: string | undefined, affected: string | undefined, artifact: string | undefined, artifactOwner: string | undefined, artifactRevision: bigint | undefined, assignee: TextChange | undefined, author: Author, blocking: boolean | undefined, desc: string | undefined, disposition: string | undefined, evidence: string | undefined, findingStatus: string | undefined, ifRevision: bigint | undefined, next: TextChange | undefined, options: Array<string> | undefined, position: TextChange | undefined, prUrl: TextChange | undefined, project: string, reason: string | undefined, removeTags: Array<string> | undefined, requestKey: string | undefined, severity: string | undefined, status: string | undefined, tags: Array<string> | undefined, task: string, title: string | undefined, workingRevision: string | undefined) {
        this._lens = lens
        this._verdict = verdict
        this._revisionReviewed = revisionReviewed
        this._addTags = addTags
        this._acceptance = acceptance
        this._affected = affected
        this._artifact = artifact
        this._artifactOwner = artifactOwner
        this._artifactRevision = artifactRevision
        this._assignee = assignee
        this._author = author
        this._blocking = blocking
        this._desc = desc
        this._disposition = disposition
        this._evidence = evidence
        this._findingStatus = findingStatus
        this._ifRevision = ifRevision
        this._next = next
        this._options = options
        this._position = position
        this._prUrl = prUrl
        this._project = project
        this._reason = reason
        this._removeTags = removeTags
        this._requestKey = requestKey
        this._severity = severity
        this._status = status
        this._tags = tags
        this._task = task
        this._title = title
        this._workingRevision = workingRevision
    }

    public get lens(): TextChange | undefined {
        return this._lens;
    }
    public get verdict(): TextChange | undefined {
        return this._verdict;
    }
    public get revisionReviewed(): TextChange | undefined {
        return this._revisionReviewed;
    }
    public get addTags(): Array<string> | undefined {
        return this._addTags;
    }
    public get acceptance(): string | undefined {
        return this._acceptance;
    }
    public get affected(): string | undefined {
        return this._affected;
    }
    public get artifact(): string | undefined {
        return this._artifact;
    }
    public get artifactOwner(): string | undefined {
        return this._artifactOwner;
    }
    public get artifactRevision(): bigint | undefined {
        return this._artifactRevision;
    }
    public get assignee(): TextChange | undefined {
        return this._assignee;
    }
    public get author(): Author {
        return this._author;
    }
    public get blocking(): boolean | undefined {
        return this._blocking;
    }
    public get desc(): string | undefined {
        return this._desc;
    }
    public get disposition(): string | undefined {
        return this._disposition;
    }
    public get evidence(): string | undefined {
        return this._evidence;
    }
    public get findingStatus(): string | undefined {
        return this._findingStatus;
    }
    public get ifRevision(): bigint | undefined {
        return this._ifRevision;
    }
    public get next(): TextChange | undefined {
        return this._next;
    }
    public get options(): Array<string> | undefined {
        return this._options;
    }
    public get position(): TextChange | undefined {
        return this._position;
    }
    public get prUrl(): TextChange | undefined {
        return this._prUrl;
    }
    public get project(): string {
        return this._project;
    }
    public get reason(): string | undefined {
        return this._reason;
    }
    public get removeTags(): Array<string> | undefined {
        return this._removeTags;
    }
    public get requestKey(): string | undefined {
        return this._requestKey;
    }
    public get severity(): string | undefined {
        return this._severity;
    }
    public get status(): string | undefined {
        return this._status;
    }
    public get tags(): Array<string> | undefined {
        return this._tags;
    }
    public get task(): string {
        return this._task;
    }
    public get title(): string | undefined {
        return this._title;
    }
    public get workingRevision(): string | undefined {
        return this._workingRevision;
    }

    public toJSON(): Record<string, unknown> {
        return {
            lens: this._lens !== undefined ? this._lens : undefined,
            verdict: this._verdict !== undefined ? this._verdict : undefined,
            revisionReviewed: this._revisionReviewed !== undefined ? this._revisionReviewed : undefined,
            addTags: this._addTags !== undefined ? this._addTags : undefined,
            acceptance: this._acceptance !== undefined ? this._acceptance : undefined,
            affected: this._affected !== undefined ? this._affected : undefined,
            artifact: this._artifact !== undefined ? this._artifact : undefined,
            artifactOwner: this._artifactOwner !== undefined ? this._artifactOwner : undefined,
            artifactRevision: this._artifactRevision !== undefined ? this._artifactRevision : undefined,
            assignee: this._assignee !== undefined ? this._assignee : undefined,
            author: this._author,
            blocking: this._blocking !== undefined ? this._blocking : undefined,
            desc: this._desc !== undefined ? this._desc : undefined,
            disposition: this._disposition !== undefined ? this._disposition : undefined,
            evidence: this._evidence !== undefined ? this._evidence : undefined,
            findingStatus: this._findingStatus !== undefined ? this._findingStatus : undefined,
            ifRevision: this._ifRevision !== undefined ? this._ifRevision : undefined,
            next: this._next !== undefined ? this._next : undefined,
            options: this._options !== undefined ? this._options : undefined,
            position: this._position !== undefined ? this._position : undefined,
            prUrl: this._prUrl !== undefined ? this._prUrl : undefined,
            project: this._project,
            reason: this._reason !== undefined ? this._reason : undefined,
            removeTags: this._removeTags !== undefined ? this._removeTags : undefined,
            requestKey: this._requestKey !== undefined ? this._requestKey : undefined,
            severity: this._severity !== undefined ? this._severity : undefined,
            status: this._status !== undefined ? this._status : undefined,
            tags: this._tags !== undefined ? this._tags : undefined,
            task: this._task,
            title: this._title !== undefined ? this._title : undefined,
            workingRevision: this._workingRevision !== undefined ? this._workingRevision : undefined
        };
    }

    public with(overrides: {lens?: TextChange | undefined; verdict?: TextChange | undefined; revisionReviewed?: TextChange | undefined; addTags?: Array<string> | undefined; acceptance?: string | undefined; affected?: string | undefined; artifact?: string | undefined; artifactOwner?: string | undefined; artifactRevision?: bigint | undefined; assignee?: TextChange | undefined; author?: Author; blocking?: boolean | undefined; desc?: string | undefined; disposition?: string | undefined; evidence?: string | undefined; findingStatus?: string | undefined; ifRevision?: bigint | undefined; next?: TextChange | undefined; options?: Array<string> | undefined; position?: TextChange | undefined; prUrl?: TextChange | undefined; project?: string; reason?: string | undefined; removeTags?: Array<string> | undefined; requestKey?: string | undefined; severity?: string | undefined; status?: string | undefined; tags?: Array<string> | undefined; task?: string; title?: string | undefined; workingRevision?: string | undefined}): In {
        return new In(
            'lens' in overrides ? overrides.lens! : this._lens,
            'verdict' in overrides ? overrides.verdict! : this._verdict,
            'revisionReviewed' in overrides ? overrides.revisionReviewed! : this._revisionReviewed,
            'addTags' in overrides ? overrides.addTags! : this._addTags,
            'acceptance' in overrides ? overrides.acceptance! : this._acceptance,
            'affected' in overrides ? overrides.affected! : this._affected,
            'artifact' in overrides ? overrides.artifact! : this._artifact,
            'artifactOwner' in overrides ? overrides.artifactOwner! : this._artifactOwner,
            'artifactRevision' in overrides ? overrides.artifactRevision! : this._artifactRevision,
            'assignee' in overrides ? overrides.assignee! : this._assignee,
            'author' in overrides ? overrides.author! : this._author,
            'blocking' in overrides ? overrides.blocking! : this._blocking,
            'desc' in overrides ? overrides.desc! : this._desc,
            'disposition' in overrides ? overrides.disposition! : this._disposition,
            'evidence' in overrides ? overrides.evidence! : this._evidence,
            'findingStatus' in overrides ? overrides.findingStatus! : this._findingStatus,
            'ifRevision' in overrides ? overrides.ifRevision! : this._ifRevision,
            'next' in overrides ? overrides.next! : this._next,
            'options' in overrides ? overrides.options! : this._options,
            'position' in overrides ? overrides.position! : this._position,
            'prUrl' in overrides ? overrides.prUrl! : this._prUrl,
            'project' in overrides ? overrides.project! : this._project,
            'reason' in overrides ? overrides.reason! : this._reason,
            'removeTags' in overrides ? overrides.removeTags! : this._removeTags,
            'requestKey' in overrides ? overrides.requestKey! : this._requestKey,
            'severity' in overrides ? overrides.severity! : this._severity,
            'status' in overrides ? overrides.status! : this._status,
            'tags' in overrides ? overrides.tags! : this._tags,
            'task' in overrides ? overrides.task! : this._task,
            'title' in overrides ? overrides.title! : this._title,
            'workingRevision' in overrides ? overrides.workingRevision! : this._workingRevision
        );
    }

    public static fromPlain(obj: {lens: TextChange | undefined; verdict: TextChange | undefined; revisionReviewed: TextChange | undefined; addTags: Array<string> | undefined; acceptance: string | undefined; affected: string | undefined; artifact: string | undefined; artifactOwner: string | undefined; artifactRevision: bigint | undefined; assignee: TextChange | undefined; author: Author; blocking: boolean | undefined; desc: string | undefined; disposition: string | undefined; evidence: string | undefined; findingStatus: string | undefined; ifRevision: bigint | undefined; next: TextChange | undefined; options: Array<string> | undefined; position: TextChange | undefined; prUrl: TextChange | undefined; project: string; reason: string | undefined; removeTags: Array<string> | undefined; requestKey: string | undefined; severity: string | undefined; status: string | undefined; tags: Array<string> | undefined; task: string; title: string | undefined; workingRevision: string | undefined}): In {
        return new In(
            obj.lens,
            obj.verdict,
            obj.revisionReviewed,
            obj.addTags,
            obj.acceptance,
            obj.affected,
            obj.artifact,
            obj.artifactOwner,
            obj.artifactRevision,
            obj.assignee,
            obj.author,
            obj.blocking,
            obj.desc,
            obj.disposition,
            obj.evidence,
            obj.findingStatus,
            obj.ifRevision,
            obj.next,
            obj.options,
            obj.position,
            obj.prUrl,
            obj.project,
            obj.reason,
            obj.removeTags,
            obj.requestKey,
            obj.severity,
            obj.status,
            obj.tags,
            obj.task,
            obj.title,
            obj.workingRevision
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return In.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return In.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/TaskService/taskUpdate#in'
    public baboonTypeIdentifier() {
        return In.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return In.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return In.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return In.BaboonMinReaderVersions
    }
    public static jsonCodec(): In_JsonCodec {
        return In_JsonCodec.instance
    }
    public static binCodec(): In_UEBACodec {
        return In_UEBACodec.instance
    }
}

export class In_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: In): unknown {
        if (this !== In_JsonCodec.lazyInstance.value) {
          return In_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "lens": value.lens === undefined ? null : TextChange_JsonCodec.instance.encode(BaboonCodecContext.Default, value.lens),
            "verdict": value.verdict === undefined ? null : TextChange_JsonCodec.instance.encode(BaboonCodecContext.Default, value.verdict),
            "revisionReviewed": value.revisionReviewed === undefined ? null : TextChange_JsonCodec.instance.encode(BaboonCodecContext.Default, value.revisionReviewed),
            "addTags": value.addTags === undefined ? null : Array.from(value.addTags),
            "acceptance": value.acceptance === undefined ? null : value.acceptance,
            "affected": value.affected === undefined ? null : value.affected,
            "artifact": value.artifact === undefined ? null : value.artifact,
            "artifactOwner": value.artifactOwner === undefined ? null : value.artifactOwner,
            "artifactRevision": value.artifactRevision === undefined ? null : value.artifactRevision.toString(),
            "assignee": value.assignee === undefined ? null : TextChange_JsonCodec.instance.encode(BaboonCodecContext.Default, value.assignee),
            "author": Author_JsonCodec.instance.encode(BaboonCodecContext.Default, value.author),
            "blocking": value.blocking === undefined ? null : value.blocking,
            "desc": value.desc === undefined ? null : value.desc,
            "disposition": value.disposition === undefined ? null : value.disposition,
            "evidence": value.evidence === undefined ? null : value.evidence,
            "findingStatus": value.findingStatus === undefined ? null : value.findingStatus,
            "ifRevision": value.ifRevision === undefined ? null : value.ifRevision.toString(),
            "next": value.next === undefined ? null : TextChange_JsonCodec.instance.encode(BaboonCodecContext.Default, value.next),
            "options": value.options === undefined ? null : Array.from(value.options),
            "position": value.position === undefined ? null : TextChange_JsonCodec.instance.encode(BaboonCodecContext.Default, value.position),
            "prUrl": value.prUrl === undefined ? null : TextChange_JsonCodec.instance.encode(BaboonCodecContext.Default, value.prUrl),
            "project": value.project,
            "reason": value.reason === undefined ? null : value.reason,
            "removeTags": value.removeTags === undefined ? null : Array.from(value.removeTags),
            "requestKey": value.requestKey === undefined ? null : value.requestKey,
            "severity": value.severity === undefined ? null : value.severity,
            "status": value.status === undefined ? null : value.status,
            "tags": value.tags === undefined ? null : Array.from(value.tags),
            "task": value.task,
            "title": value.title === undefined ? null : value.title,
            "workingRevision": value.workingRevision === undefined ? null : value.workingRevision,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): In {
        if (this !== In_JsonCodec .lazyInstance.value) {
            return In_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new In (
            obj["lens"] === undefined || obj["lens"] === null ? undefined : obj["lens"] === undefined || obj["lens"] === null ? undefined : TextChange_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["lens"]),
            obj["verdict"] === undefined || obj["verdict"] === null ? undefined : obj["verdict"] === undefined || obj["verdict"] === null ? undefined : TextChange_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["verdict"]),
            obj["revisionReviewed"] === undefined || obj["revisionReviewed"] === null ? undefined : obj["revisionReviewed"] === undefined || obj["revisionReviewed"] === null ? undefined : TextChange_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["revisionReviewed"]),
            obj["addTags"] === undefined || obj["addTags"] === null ? undefined : obj["addTags"] === undefined || obj["addTags"] === null ? undefined : (obj["addTags"] as unknown[]).map(item => item as string),
            obj["acceptance"] === undefined || obj["acceptance"] === null ? undefined : obj["acceptance"] === undefined || obj["acceptance"] === null ? undefined : obj["acceptance"] as string,
            obj["affected"] === undefined || obj["affected"] === null ? undefined : obj["affected"] === undefined || obj["affected"] === null ? undefined : obj["affected"] as string,
            obj["artifact"] === undefined || obj["artifact"] === null ? undefined : obj["artifact"] === undefined || obj["artifact"] === null ? undefined : obj["artifact"] as string,
            obj["artifactOwner"] === undefined || obj["artifactOwner"] === null ? undefined : obj["artifactOwner"] === undefined || obj["artifactOwner"] === null ? undefined : obj["artifactOwner"] as string,
            obj["artifactRevision"] === undefined || obj["artifactRevision"] === null ? undefined : obj["artifactRevision"] === undefined || obj["artifactRevision"] === null ? undefined : BaboonInt64.read(obj["artifactRevision"], "i64/u64"),
            obj["assignee"] === undefined || obj["assignee"] === null ? undefined : obj["assignee"] === undefined || obj["assignee"] === null ? undefined : TextChange_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["assignee"]),
            Author_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["author"]),
            obj["blocking"] === undefined || obj["blocking"] === null ? undefined : obj["blocking"] === undefined || obj["blocking"] === null ? undefined : obj["blocking"] as boolean,
            obj["desc"] === undefined || obj["desc"] === null ? undefined : obj["desc"] === undefined || obj["desc"] === null ? undefined : obj["desc"] as string,
            obj["disposition"] === undefined || obj["disposition"] === null ? undefined : obj["disposition"] === undefined || obj["disposition"] === null ? undefined : obj["disposition"] as string,
            obj["evidence"] === undefined || obj["evidence"] === null ? undefined : obj["evidence"] === undefined || obj["evidence"] === null ? undefined : obj["evidence"] as string,
            obj["findingStatus"] === undefined || obj["findingStatus"] === null ? undefined : obj["findingStatus"] === undefined || obj["findingStatus"] === null ? undefined : obj["findingStatus"] as string,
            obj["ifRevision"] === undefined || obj["ifRevision"] === null ? undefined : obj["ifRevision"] === undefined || obj["ifRevision"] === null ? undefined : BaboonInt64.read(obj["ifRevision"], "i64/u64"),
            obj["next"] === undefined || obj["next"] === null ? undefined : obj["next"] === undefined || obj["next"] === null ? undefined : TextChange_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["next"]),
            obj["options"] === undefined || obj["options"] === null ? undefined : obj["options"] === undefined || obj["options"] === null ? undefined : (obj["options"] as unknown[]).map(item => item as string),
            obj["position"] === undefined || obj["position"] === null ? undefined : obj["position"] === undefined || obj["position"] === null ? undefined : TextChange_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["position"]),
            obj["prUrl"] === undefined || obj["prUrl"] === null ? undefined : obj["prUrl"] === undefined || obj["prUrl"] === null ? undefined : TextChange_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["prUrl"]),
            obj["project"] as string,
            obj["reason"] === undefined || obj["reason"] === null ? undefined : obj["reason"] === undefined || obj["reason"] === null ? undefined : obj["reason"] as string,
            obj["removeTags"] === undefined || obj["removeTags"] === null ? undefined : obj["removeTags"] === undefined || obj["removeTags"] === null ? undefined : (obj["removeTags"] as unknown[]).map(item => item as string),
            obj["requestKey"] === undefined || obj["requestKey"] === null ? undefined : obj["requestKey"] === undefined || obj["requestKey"] === null ? undefined : obj["requestKey"] as string,
            obj["severity"] === undefined || obj["severity"] === null ? undefined : obj["severity"] === undefined || obj["severity"] === null ? undefined : obj["severity"] as string,
            obj["status"] === undefined || obj["status"] === null ? undefined : obj["status"] === undefined || obj["status"] === null ? undefined : obj["status"] as string,
            obj["tags"] === undefined || obj["tags"] === null ? undefined : obj["tags"] === undefined || obj["tags"] === null ? undefined : (obj["tags"] as unknown[]).map(item => item as string),
            obj["task"] as string,
            obj["title"] === undefined || obj["title"] === null ? undefined : obj["title"] === undefined || obj["title"] === null ? undefined : obj["title"] as string,
            obj["workingRevision"] === undefined || obj["workingRevision"] === null ? undefined : obj["workingRevision"] === undefined || obj["workingRevision"] === null ? undefined : obj["workingRevision"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return In_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return In_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/TaskService/taskUpdate#in'
    public baboonTypeIdentifier() {
        return In_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new In_JsonCodec())
    public static get instance(): In_JsonCodec {
        return In_JsonCodec.lazyInstance.value
    }
}

export class In_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: In, writer: BaboonBinWriter): void {
        if (this !== In_UEBACodec.lazyInstance.value) {
            In_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.lens === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                TextChange_UEBACodec.instance.encode(ctx, value.lens, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.verdict === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                TextChange_UEBACodec.instance.encode(ctx, value.verdict, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.revisionReviewed === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                TextChange_UEBACodec.instance.encode(ctx, value.revisionReviewed, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.addTags === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.addTags).length);
                for (const item of value.addTags) {
                    BinTools.writeString(buffer, item);
                }
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.acceptance === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.acceptance);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.affected === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.affected);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.artifact === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.artifact);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.artifactOwner === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.artifactOwner);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.artifactRevision === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.artifactRevision);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.assignee === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                TextChange_UEBACodec.instance.encode(ctx, value.assignee, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                Author_UEBACodec.instance.encode(ctx, value.author, buffer);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.blocking === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.blocking);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([2, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.desc === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.desc);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.disposition === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.disposition);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.evidence === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.evidence);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.findingStatus === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.findingStatus);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.ifRevision === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.ifRevision);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.next === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                TextChange_UEBACodec.instance.encode(ctx, value.next, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.options === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.options).length);
                for (const item of value.options) {
                    BinTools.writeString(buffer, item);
                }
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.position === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                TextChange_UEBACodec.instance.encode(ctx, value.position, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.prUrl === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                TextChange_UEBACodec.instance.encode(ctx, value.prUrl, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.project);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.reason === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.reason);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.removeTags === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.removeTags).length);
                for (const item of value.removeTags) {
                    BinTools.writeString(buffer, item);
                }
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.requestKey === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.requestKey);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.severity === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.severity);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.status === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.status);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.tags === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.tags).length);
                for (const item of value.tags) {
                    BinTools.writeString(buffer, item);
                }
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.task);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.title === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.title);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.workingRevision === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.workingRevision);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            if (value.lens === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                TextChange_UEBACodec.instance.encode(ctx, value.lens, writer);
            }
            if (value.verdict === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                TextChange_UEBACodec.instance.encode(ctx, value.verdict, writer);
            }
            if (value.revisionReviewed === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                TextChange_UEBACodec.instance.encode(ctx, value.revisionReviewed, writer);
            }
            if (value.addTags === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.addTags).length);
                for (const item of value.addTags) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.acceptance === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.acceptance);
            }
            if (value.affected === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.affected);
            }
            if (value.artifact === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.artifact);
            }
            if (value.artifactOwner === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.artifactOwner);
            }
            if (value.artifactRevision === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.artifactRevision);
            }
            if (value.assignee === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                TextChange_UEBACodec.instance.encode(ctx, value.assignee, writer);
            }
            Author_UEBACodec.instance.encode(ctx, value.author, writer);
            if (value.blocking === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.blocking);
            }
            if (value.desc === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.desc);
            }
            if (value.disposition === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.disposition);
            }
            if (value.evidence === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.evidence);
            }
            if (value.findingStatus === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.findingStatus);
            }
            if (value.ifRevision === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.ifRevision);
            }
            if (value.next === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                TextChange_UEBACodec.instance.encode(ctx, value.next, writer);
            }
            if (value.options === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.options).length);
                for (const item of value.options) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.position === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                TextChange_UEBACodec.instance.encode(ctx, value.position, writer);
            }
            if (value.prUrl === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                TextChange_UEBACodec.instance.encode(ctx, value.prUrl, writer);
            }
            BinTools.writeString(writer, value.project);
            if (value.reason === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.reason);
            }
            if (value.removeTags === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.removeTags).length);
                for (const item of value.removeTags) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.requestKey === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.requestKey);
            }
            if (value.severity === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.severity);
            }
            if (value.status === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.status);
            }
            if (value.tags === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.tags).length);
                for (const item of value.tags) {
                    BinTools.writeString(writer, item);
                }
            }
            BinTools.writeString(writer, value.task);
            if (value.title === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.title);
            }
            if (value.workingRevision === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.workingRevision);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): In {
        if (this !== In_UEBACodec .lazyInstance.value) {
            return In_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 31);
        if (ctx.useIndices && indexCount !== 31) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const lens = (BinTools.readByte(reader) === 0 ? undefined : TextChange_UEBACodec.instance.decode(ctx, reader));
        const verdict = (BinTools.readByte(reader) === 0 ? undefined : TextChange_UEBACodec.instance.decode(ctx, reader));
        const revisionReviewed = (BinTools.readByte(reader) === 0 ? undefined : TextChange_UEBACodec.instance.decode(ctx, reader));
        const addTags = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const acceptance = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const affected = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const artifact = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const artifactOwner = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const artifactRevision = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const assignee = (BinTools.readByte(reader) === 0 ? undefined : TextChange_UEBACodec.instance.decode(ctx, reader));
        const author = Author_UEBACodec.instance.decode(ctx, reader);
        const blocking = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const desc = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const disposition = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const evidence = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const findingStatus = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const ifRevision = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const next = (BinTools.readByte(reader) === 0 ? undefined : TextChange_UEBACodec.instance.decode(ctx, reader));
        const options = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const position = (BinTools.readByte(reader) === 0 ? undefined : TextChange_UEBACodec.instance.decode(ctx, reader));
        const prUrl = (BinTools.readByte(reader) === 0 ? undefined : TextChange_UEBACodec.instance.decode(ctx, reader));
        const project = BinTools.readString(reader);
        const reason = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const removeTags = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const requestKey = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const severity = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const status = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const tags = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const task = BinTools.readString(reader);
        const title = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const workingRevision = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        return new In(
            lens,
            verdict,
            revisionReviewed,
            addTags,
            acceptance,
            affected,
            artifact,
            artifactOwner,
            artifactRevision,
            assignee,
            author,
            blocking,
            desc,
            disposition,
            evidence,
            findingStatus,
            ifRevision,
            next,
            options,
            position,
            prUrl,
            project,
            reason,
            removeTags,
            requestKey,
            severity,
            status,
            tags,
            task,
            title,
            workingRevision,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return In_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return In_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/TaskService/taskUpdate#in'
    public baboonTypeIdentifier() {
        return In_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new In_UEBACodec())
    public static get instance(): In_UEBACodec {
        return In_UEBACodec.lazyInstance.value
    }
}